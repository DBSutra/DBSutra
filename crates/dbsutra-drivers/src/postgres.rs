use anyhow::{Context, Result};
use async_trait::async_trait;
use compact_str::ToCompactString;
use rustls::ClientConfig;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use tokio_postgres::{Client, NoTls, Row, types::Type};
use tokio_postgres_rustls::MakeRustlsConnect;
use dbsutra_core::{
    CatalogSnapshot, ColumnInfo, ColumnMeta, ConnectionProfile, DataTypeInfo, DatabaseInfo,
    EngineKind, EventTriggerInfo, ExtensionInfo, ForeignKeyInfo, GridData, IndexInfo, QueryResult,
    RoleInfo, RoutineInfo, RoutineKind, RoutineParam, SchemaInfo, SequenceInfo, TableInfo,
    TableKind, TableRef, TlsMode, TriggerInfo, Value,
};

use crate::driver::{DatabaseSession, ObjectKind};

pub struct PostgresSession {
    client: Client,
    engine: EngineKind,
    database: String,
    read_only: bool,
}

impl PostgresSession {
    pub async fn connect(profile: &ConnectionProfile) -> Result<Self> {
        let mut cfg = tokio_postgres::Config::new();
        if let Some(uri) = &profile.uri
            && !uri.is_empty()
        {
            cfg = uri.parse().context("Invalid PostgreSQL URI")?;
        } else {
            cfg.host(&profile.host);
            cfg.port(profile.effective_port());
            if !profile.username.is_empty() {
                cfg.user(&profile.username);
            }
            if !profile.password.is_empty() {
                cfg.password(&profile.password);
            }
            if !profile.database.is_empty() {
                cfg.dbname(&profile.database);
            }
        }
        cfg.application_name("DBSutra");

        let client = match profile.tls_mode {
            TlsMode::Disable => {
                let (client, connection) = cfg.connect(NoTls).await?;
                tokio::spawn(async move {
                    if let Err(err) = connection.await {
                        tracing::warn!("PostgreSQL connection error: {err}");
                    }
                });
                client
            }
            _ => {
                let mut root_store = rustls::RootCertStore::empty();
                root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
                let tls_cfg = ClientConfig::builder()
                    .with_root_certificates(root_store)
                    .with_no_client_auth();
                let connector = MakeRustlsConnect::new(tls_cfg);
                match cfg.connect(connector).await {
                    Ok((client, connection)) => {
                        tokio::spawn(async move {
                            if let Err(err) = connection.await {
                                tracing::warn!("PostgreSQL TLS connection error: {err}");
                            }
                        });
                        client
                    }
                    Err(err) if matches!(profile.tls_mode, TlsMode::Prefer) => {
                        tracing::debug!("PostgreSQL TLS preferred failed ({err}), falling back to plaintext");
                        let (client, connection) = cfg.connect(NoTls).await?;
                        tokio::spawn(async move {
                            if let Err(err) = connection.await {
                                tracing::warn!("PostgreSQL connection error: {err}");
                            }
                        });
                        client
                    }
                    Err(err) => return Err(err.into()),
                }
            }
        };

        Ok(Self {
            client,
            engine: EngineKind::PostgreSql,
            database: profile.database.clone(),
            read_only: profile.read_only,
        })
    }
}

#[async_trait]
impl DatabaseSession for PostgresSession {
    fn engine(&self) -> &EngineKind {
        &self.engine
    }

    async fn ping(&self) -> Result<()> {
        self.client.simple_query("SELECT 1").await?;
        Ok(())
    }

    async fn introspect_catalog(&self) -> Result<CatalogSnapshot> {
        // Pipeline all 8 PostgreSQL metadata queries concurrently over tokio-postgres multiplexing!
        let (
            version_res,
            table_rows_res,
            col_rows_res,
            pk_rows_res,
            routine_rows_res,
            idx_rows_res,
            fk_rows_res,
            trg_rows_res,
        ) = tokio::join!(
            self.client.query_one("SELECT version()", &[]),
            self.client.query(
                "SELECT n.nspname, c.relname, c.relkind::text, c.reltuples::bigint
                 FROM pg_class c
                 JOIN pg_namespace n ON n.oid = c.relnamespace
                 WHERE n.nspname NOT IN ('pg_catalog', 'information_schema', 'pg_toast')
                   AND c.relkind IN ('r', 'p', 'f', 'v', 'm')
                 ORDER BY n.nspname, c.relname",
                &[],
            ),
            self.client.query(
                "SELECT table_schema, table_name, column_name, data_type, is_nullable, column_default
                 FROM information_schema.columns
                 WHERE table_schema NOT IN ('pg_catalog', 'information_schema')
                 ORDER BY table_schema, table_name, ordinal_position",
                &[],
            ),
            self.client.query(
                "SELECT kcu.table_schema, kcu.table_name, kcu.column_name
                 FROM information_schema.table_constraints tc
                 JOIN information_schema.key_column_usage kcu
                   ON tc.constraint_name = kcu.constraint_name
                  AND tc.table_schema = kcu.table_schema
                 WHERE tc.constraint_type = 'PRIMARY KEY'",
                &[],
            ),
            self.client.query(
                "SELECT n.nspname, p.proname, p.prokind::text, l.lanname,
                        CASE WHEN p.prokind = 'a' THEN format_type(p.prorettype, NULL) ELSE pg_get_function_result(p.oid) END,
                        COALESCE(pg_get_function_arguments(p.oid), '')
                 FROM pg_proc p
                 JOIN pg_namespace n ON n.oid = p.pronamespace
                 JOIN pg_language l ON l.oid = p.prolang
                 WHERE n.nspname NOT IN ('pg_catalog', 'information_schema')
                 ORDER BY n.nspname, p.proname
                 LIMIT 500",
                &[],
            ),
            self.client.query(
                "SELECT schemaname, tablename, indexname, indexdef FROM pg_indexes
                 WHERE schemaname NOT IN ('pg_catalog', 'information_schema')",
                &[],
            ),
            self.client.query(
                "SELECT tc.table_schema, tc.table_name, tc.constraint_name,
                        kcu.column_name, ccu.table_schema, ccu.table_name, ccu.column_name
                 FROM information_schema.table_constraints tc
                 JOIN information_schema.key_column_usage kcu
                   ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema
                 JOIN information_schema.constraint_column_usage ccu
                   ON ccu.constraint_name = tc.constraint_name AND ccu.table_schema = tc.table_schema
                 WHERE tc.constraint_type = 'FOREIGN KEY'",
                &[],
            ),
            self.client.query(
                "SELECT event_object_schema, event_object_table, trigger_name, action_timing, event_manipulation, action_statement
                 FROM information_schema.triggers",
                &[],
            ),
        );

        let version: String = version_res
            .map(|r| r.get::<_, String>(0))
            .unwrap_or_else(|_| "PostgreSQL".to_string());

        let mut schemas: BTreeMap<String, SchemaInfo> = BTreeMap::new();
        let table_rows = table_rows_res?;
        let col_rows = col_rows_res?;
        let pk_rows = pk_rows_res.unwrap_or_default();

        let mut pk_set = std::collections::HashSet::new();
        for r in pk_rows {
            pk_set.insert((
                r.get::<_, String>(0),
                r.get::<_, String>(1),
                r.get::<_, String>(2),
            ));
        }

        let mut cols_by_table: BTreeMap<(String, String), Vec<ColumnInfo>> = BTreeMap::new();
        for r in col_rows {
            let sname: String = r.get(0);
            let tname: String = r.get(1);
            let cname: String = r.get(2);
            let dtype: String = r.get(3);
            let nullable = r.get::<_, String>(4) == "YES";
            let default_value: Option<String> = r.get(5);
            let is_pk = pk_set.contains(&(sname.clone(), tname.clone(), cname.clone()));
            cols_by_table
                .entry((sname, tname))
                .or_default()
                .push(ColumnInfo {
                    name: cname,
                    data_type: dtype,
                    nullable,
                    default_value,
                    is_primary_key: is_pk,
                    is_unique: is_pk,
                    auto_increment: false,
                    comment: None,
                });
        }

        for r in table_rows {
            let sname: String = r.get(0);
            let tname: String = r.get(1);
            let relkind: String = r.get(2);
            let reltuples: i64 = r.get::<_, Option<i64>>(3).unwrap_or(0);
            let kind = match relkind.as_str() {
                "v" => TableKind::View,
                "m" => TableKind::MaterializedView,
                "f" => TableKind::ExternalTable,
                _ => TableKind::Table,
            };
            let columns = cols_by_table
                .remove(&(sname.clone(), tname.clone()))
                .unwrap_or_default();

            let schema_entry = schemas
                .entry(sname.clone())
                .or_insert_with(|| SchemaInfo {
                    name: sname.clone(),
                    ..Default::default()
                });
            let info = TableInfo {
                schema: Some(sname),
                name: tname,
                kind,
                row_count_estimate: if reltuples >= 0 {
                    Some(reltuples as u64)
                } else {
                    None
                },
                columns,
                indexes: Vec::new(),
                foreign_keys: Vec::new(),
                triggers: Vec::new(),
                ddl: None,
            };
            if matches!(kind, TableKind::View | TableKind::MaterializedView) {
                schema_entry.views.push(info);
            } else {
                schema_entry.tables.push(info);
            }
        }

        // Stored Functions & Procedures
        if let Ok(routine_rows) = routine_rows_res {
            for r in routine_rows {
                let sname: String = r.get(0);
                let pname: String = r.get(1);
                let prokind: String = r.get(2);
                let lang: Option<String> = r.get(3);
                let ret: Option<String> = r.get(4);
                let args: String = r.get::<_, Option<String>>(5).unwrap_or_default();
                let params = args
                    .split(',')
                    .filter(|s| !s.trim().is_empty())
                    .map(|arg| RoutineParam {
                        name: arg.trim().to_string(),
                        mode: "IN".to_string(),
                        data_type: String::new(),
                    })
                    .collect();

                let schema_entry = schemas
                    .entry(sname.clone())
                    .or_insert_with(|| SchemaInfo {
                        name: sname.clone(),
                        ..Default::default()
                    });
                schema_entry.routines.push(RoutineInfo {
                    schema: Some(sname),
                    name: pname,
                    kind: match prokind.as_str() {
                        "p" => RoutineKind::Procedure,
                        "a" => RoutineKind::Aggregate,
                        _ => RoutineKind::Function,
                    },
                    language: lang,
                    return_type: ret,
                    params,
                    definition: None,
                });
            }
        }

        // Triggers & Indexes & FKs summary
        if let Ok(idx_rows) = idx_rows_res {
            for r in idx_rows {
                let sname: String = r.get(0);
                let tname: String = r.get(1);
                let iname: String = r.get(2);
                let idef: String = r.get(3);
                if let Some(schema) = schemas.get_mut(&sname)
                    && let Some(tbl) = schema.tables.iter_mut().find(|t| t.name == tname)
                {
                    tbl.indexes.push(IndexInfo {
                        name: iname,
                        columns: Vec::new(),
                        unique: idef.to_ascii_uppercase().contains("UNIQUE INDEX"),
                        index_type: Some("BTREE".to_string()),
                    });
                }
            }
        }

        if let Ok(fk_rows) = fk_rows_res {
            for r in fk_rows {
                let sname: String = r.get(0);
                let tname: String = r.get(1);
                if let Some(schema) = schemas.get_mut(&sname)
                    && let Some(tbl) = schema.tables.iter_mut().find(|t| t.name == tname)
                {
                    tbl.foreign_keys.push(ForeignKeyInfo {
                        name: r.get(2),
                        column: r.get(3),
                        ref_schema: r.get(4),
                        ref_table: r.get(5),
                        ref_column: r.get(6),
                        on_update: None,
                        on_delete: None,
                    });
                }
            }
        }

        if let Ok(trg_rows) = trg_rows_res {
            for r in trg_rows {
                let sname: String = r.get(0);
                let tname: String = r.get(1);
                if let Some(schema) = schemas.get_mut(&sname)
                    && let Some(tbl) = schema.tables.iter_mut().find(|t| t.name == tname)
                {
                    tbl.triggers.push(TriggerInfo {
                        name: r.get(2),
                        timing: r.get(3),
                        event: r.get(4),
                        definition: r.get(5),
                    });
                }
            }
        }

        // Extended metadata for Complete Details Explorer mode (graceful fallback on restricted roles)
        let (seq_res, type_res, ext_res, evtrg_res, roles_res) = tokio::join!(
            self.client.query(
                "SELECT sequence_schema, sequence_name, data_type::text, start_value::bigint, increment::bigint
                 FROM information_schema.sequences
                 WHERE sequence_schema NOT IN ('pg_catalog', 'information_schema')
                 ORDER BY sequence_schema, sequence_name",
                &[],
            ),
            self.client.query(
                "SELECT n.nspname, t.typname, t.typtype::text
                 FROM pg_type t
                 JOIN pg_namespace n ON n.oid = t.typnamespace
                 WHERE n.nspname NOT IN ('pg_catalog', 'information_schema', 'pg_toast')
                   AND t.typtype IN ('c', 'd', 'e', 'r', 'm')
                   AND NOT EXISTS (
                       SELECT 1 FROM pg_class c
                       WHERE c.oid = t.typrelid AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
                   )
                 ORDER BY n.nspname, t.typname
                 LIMIT 300",
                &[],
            ),
            self.client.query(
                "SELECT e.extname, e.extversion, n.nspname
                 FROM pg_extension e
                 LEFT JOIN pg_namespace n ON n.oid = e.extnamespace
                 ORDER BY e.extname",
                &[],
            ),
            self.client.query(
                "SELECT evtname, evtevent, evtenabled::text
                 FROM pg_event_trigger
                 ORDER BY evtname",
                &[],
            ),
            self.client.query(
                "SELECT rolname, rolcanlogin, rolsuper
                 FROM pg_roles
                 WHERE rolname NOT LIKE 'pg_%'
                 ORDER BY rolname
                 LIMIT 200",
                &[],
            ),
        );

        if let Ok(rows) = seq_res {
            for r in rows {
                let sname: String = r.get(0);
                let schema_entry = schemas.entry(sname.clone()).or_insert_with(|| SchemaInfo {
                    name: sname,
                    ..Default::default()
                });
                schema_entry.sequences.push(SequenceInfo {
                    name: r.get(1),
                    data_type: r.get(2),
                    start_value: r.get::<_, Option<i64>>(3),
                    increment: r.get::<_, Option<i64>>(4),
                });
            }
        }

        if let Ok(rows) = type_res {
            for r in rows {
                let sname: String = r.get(0);
                let typtype: String = r.get(2);
                let kind_label = match typtype.as_str() {
                    "e" => "enum",
                    "d" => "domain",
                    "c" => "composite",
                    "r" => "range",
                    "m" => "multirange",
                    _ => "type",
                }
                .to_string();
                let schema_entry = schemas.entry(sname.clone()).or_insert_with(|| SchemaInfo {
                    name: sname,
                    ..Default::default()
                });
                schema_entry.data_types.push(DataTypeInfo {
                    name: r.get(1),
                    kind: kind_label,
                });
            }
        }

        let extensions = ext_res
            .unwrap_or_default()
            .into_iter()
            .map(|r| ExtensionInfo {
                name: r.get(0),
                version: r.get(1),
                schema: r.get(2),
            })
            .collect();

        let event_triggers = evtrg_res
            .unwrap_or_default()
            .into_iter()
            .map(|r| {
                let enabled_flag: String = r.get(2);
                EventTriggerInfo {
                    name: r.get(0),
                    event: r.get(1),
                    enabled: enabled_flag != "D",
                }
            })
            .collect();

        let roles = roles_res
            .unwrap_or_default()
            .into_iter()
            .map(|r| RoleInfo {
                name: r.get(0),
                can_login: r.get(1),
                is_superuser: r.get(2),
            })
            .collect();

        Ok(CatalogSnapshot {
            server_version: version,
            server_product: "PostgreSQL".to_string(),
            databases: vec![DatabaseInfo {
                name: if self.database.is_empty() {
                    "postgres".to_string()
                } else {
                    self.database.clone()
                },
                schemas: schemas.into_values().collect(),
                extensions,
                event_triggers,
                ..Default::default()
            }],
            roles,
        })
    }

    async fn execute(&self, query: &str, max_rows: usize) -> Result<QueryResult> {
        let started = Instant::now();
        let trimmed = query.trim();
        if self.read_only
            && !matches!(
                trimmed
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_uppercase()
                    .as_str(),
                "SELECT" | "WITH" | "EXPLAIN" | "SHOW"
            )
        {
            anyhow::bail!("Connection is in Read-Only mode.");
        }

        let stmt = self.client.prepare(trimmed).await?;
        if stmt.columns().is_empty() {
            let affected = self.client.execute(&stmt, &[]).await?;
            return Ok(QueryResult::command_ok(
                affected,
                started.elapsed().as_secs_f64() * 1000.0,
                "PostgreSQL command executed",
            ));
        }

        let columns: Vec<ColumnMeta> = stmt
            .columns()
            .iter()
            .map(|c| ColumnMeta::simple(c.name(), c.type_().name().to_ascii_uppercase()))
            .collect();

        let rows = self.client.query(&stmt, &[]).await?;
        let has_more = rows.len() > max_rows;
        let mut grid = GridData::with_capacity(columns.len(), rows.len().min(max_rows));
        for row in rows.into_iter().take(max_rows) {
            let mut vals = Vec::with_capacity(columns.len());
            for i in 0..columns.len() {
                vals.push(decode_pg_value(&row, i));
            }
            grid.push_row(vals);
        }

        Ok(QueryResult {
            columns,
            grid,
            affected_rows: None,
            execution_time_ms: started.elapsed().as_secs_f64() * 1000.0,
            total_estimated_rows: None,
            page_offset: 0,
            has_more,
            source_table: None,
            warnings: Vec::new(),
            messages: Vec::new(),
            explain_plan: None,
        })
    }

    async fn fetch_table_page(
        &self,
        schema: Option<&str>,
        table: &str,
        offset: usize,
        limit: usize,
    ) -> Result<QueryResult> {
        let target = self.engine.quote_table_ref(schema, table);
        let sql = format!("SELECT * FROM {target} LIMIT {limit} OFFSET {offset}");
        let mut res = self.execute(&sql, limit).await?;
        res.page_offset = offset;
        res.source_table = Some(TableRef::new(schema.map(ToString::to_string), table));
        Ok(res)
    }

    async fn explain(&self, query: &str) -> Result<String> {
        let clean = crate::driver::extract_first_statement(query);
        if clean.is_empty() {
            anyhow::bail!("Enter a SQL statement before running Explain.");
        }
        let already_explain = clean
            .split_whitespace()
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("explain"));
        let sql = if already_explain {
            clean
        } else {
            format!("EXPLAIN (FORMAT TEXT) {clean}")
        };
        let res = self.execute(&sql, 500).await?;
        if res.grid.col_count > 1 {
            return Ok(res.to_markdown());
        }
        let mut lines = Vec::new();
        for r in 0..res.grid.row_count {
            if let Some(v) = res.grid.get(r, 0) {
                lines.push(v.display_full());
            }
        }
        Ok(if lines.is_empty() {
            "-- Empty execution plan.".to_string()
        } else {
            lines.join("\n")
        })
    }

    async fn get_object_ddl(
        &self,
        kind: ObjectKind,
        schema: Option<&str>,
        name: &str,
    ) -> Result<String> {
        let s = schema.unwrap_or("public");
        match kind {
            ObjectKind::View => {
                let row = self
                    .client
                    .query_one(
                        "SELECT pg_get_viewdef(format('%I.%I', $1::text, $2::text)::regclass, true)",
                        &[&s, &name],
                    )
                    .await?;
                let def: String = row.get(0);
                Ok(format!(
                    "CREATE OR REPLACE VIEW {}.{}\nAS\n{def}",
                    self.engine.quote_identifier(s),
                    self.engine.quote_identifier(name)
                ))
            }
            ObjectKind::Routine => {
                let row = self
                    .client
                    .query_one(
                        "SELECT pg_get_functiondef(p.oid)
                         FROM pg_proc p
                         JOIN pg_namespace n ON n.oid = p.pronamespace
                         WHERE n.nspname = $1 AND p.proname = $2
                         LIMIT 1",
                        &[&s, &name],
                    )
                    .await?;
                Ok(row.get(0))
            }
            _ => Ok(format!("-- Use Table Inspector DDL synthesis for {s}.{name}")),
        }
    }

    async fn execute_batch_statements(&self, statements: &[String]) -> Result<u64> {
        if self.read_only {
            anyhow::bail!("Connection is in Read-Only mode.");
        }
        let batch = format!("BEGIN;\n{}\nCOMMIT;", statements.join("\n"));
        self.client.batch_execute(&batch).await?;
        Ok(statements.len() as u64)
    }

    async fn close(&self) -> Result<()> {
        Ok(())
    }
}

fn decode_pg_value(row: &Row, idx: usize) -> Value {
    let ty = row.columns()[idx].type_();
    match *ty {
        Type::BOOL => row
            .try_get::<_, Option<bool>>(idx)
            .ok()
            .flatten()
            .map(Value::Bool)
            .unwrap_or(Value::Null),
        Type::INT2 => row
            .try_get::<_, Option<i16>>(idx)
            .ok()
            .flatten()
            .map(|v| Value::I64(v as i64))
            .unwrap_or(Value::Null),
        Type::INT4 => row
            .try_get::<_, Option<i32>>(idx)
            .ok()
            .flatten()
            .map(|v| Value::I64(v as i64))
            .unwrap_or(Value::Null),
        Type::INT8 => row
            .try_get::<_, Option<i64>>(idx)
            .ok()
            .flatten()
            .map(Value::I64)
            .unwrap_or(Value::Null),
        Type::FLOAT4 => row
            .try_get::<_, Option<f32>>(idx)
            .ok()
            .flatten()
            .map(|v| Value::F64(v as f64))
            .unwrap_or(Value::Null),
        Type::FLOAT8 => row
            .try_get::<_, Option<f64>>(idx)
            .ok()
            .flatten()
            .map(Value::F64)
            .unwrap_or(Value::Null),
        Type::JSON | Type::JSONB => row
            .try_get::<_, Option<serde_json::Value>>(idx)
            .ok()
            .flatten()
            .map(|v| Value::Json(Arc::from(v.to_string())))
            .unwrap_or(Value::Null),
        Type::UUID => row
            .try_get::<_, Option<uuid::Uuid>>(idx)
            .ok()
            .flatten()
            .map(|u| Value::Uuid(*u.as_bytes()))
            .unwrap_or(Value::Null),
        Type::BYTEA => row
            .try_get::<_, Option<Vec<u8>>>(idx)
            .ok()
            .flatten()
            .map(|b| Value::Bytes(Arc::from(b.as_slice())))
            .unwrap_or(Value::Null),
        Type::TIMESTAMP => row
            .try_get::<_, Option<chrono::NaiveDateTime>>(idx)
            .ok()
            .flatten()
            .map(|dt| Value::DateTime(dt.to_compact_string()))
            .unwrap_or(Value::Null),
        Type::TIMESTAMPTZ => row
            .try_get::<_, Option<chrono::DateTime<chrono::Utc>>>(idx)
            .ok()
            .flatten()
            .map(|dt| Value::DateTime(dt.to_rfc3339().to_compact_string()))
            .unwrap_or(Value::Null),
        Type::DATE => row
            .try_get::<_, Option<chrono::NaiveDate>>(idx)
            .ok()
            .flatten()
            .map(|d| Value::DateTime(d.to_compact_string()))
            .unwrap_or(Value::Null),
        _ => row
            .try_get::<_, Option<String>>(idx)
            .ok()
            .flatten()
            .map(|s| Value::Text(s.to_compact_string()))
            .unwrap_or(Value::Null),
    }
}
