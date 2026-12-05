use crate::catalog::{ColumnInfo, TableInfo};
use crate::engine::EngineKind;

#[derive(Debug, Clone)]
pub struct TableDesignerDraft {
    pub schema: Option<String>,
    pub name: String,
    pub columns: Vec<ColumnInfo>,
    pub if_not_exists: bool,
}

impl TableDesignerDraft {
    pub fn sample(engine: &EngineKind) -> Self {
        let int_pk = match engine {
            EngineKind::PostgreSql => "BIGSERIAL",
            EngineKind::MySql | EngineKind::MariaDb => "BIGINT AUTO_INCREMENT",
            EngineKind::SqlServer => "BIGINT IDENTITY(1,1)",
            EngineKind::ClickHouse => "UInt64",
            _ => "INTEGER",
        };
        let ts_type = match engine {
            EngineKind::SqlServer => "DATETIME2",
            EngineKind::ClickHouse => "DateTime",
            _ => "TIMESTAMP",
        };
        Self {
            schema: if engine.supports_schemas() {
                Some(match engine {
                    EngineKind::SqlServer => "dbo".to_string(),
                    _ => "public".to_string(),
                })
            } else {
                None
            },
            name: "new_table".to_string(),
            if_not_exists: !matches!(engine, EngineKind::SqlServer),
            columns: vec![
                ColumnInfo {
                    name: "id".to_string(),
                    data_type: int_pk.to_string(),
                    nullable: false,
                    default_value: None,
                    is_primary_key: true,
                    is_unique: true,
                    auto_increment: true,
                    comment: Some("Primary identifier".to_string()),
                },
                ColumnInfo {
                    name: "name".to_string(),
                    data_type: "VARCHAR(255)".to_string(),
                    nullable: false,
                    default_value: None,
                    is_primary_key: false,
                    is_unique: false,
                    auto_increment: false,
                    comment: None,
                },
                ColumnInfo {
                    name: "created_at".to_string(),
                    data_type: ts_type.to_string(),
                    nullable: false,
                    default_value: Some("CURRENT_TIMESTAMP".to_string()),
                    is_primary_key: false,
                    is_unique: false,
                    auto_increment: false,
                    comment: None,
                },
            ],
        }
    }

    pub fn build_create_table_sql(&self, engine: &EngineKind) -> String {
        let table_ident = engine.quote_table_ref(self.schema.as_deref(), &self.name);
        let ine = if self.if_not_exists && !matches!(engine, EngineKind::SqlServer) {
            "IF NOT EXISTS "
        } else {
            ""
        };
        let mut lines = Vec::new();
        let mut pks = Vec::new();

        for col in &self.columns {
            let mut def = format!("    {} {}", engine.quote_identifier(&col.name), col.data_type);
            if matches!(engine, EngineKind::Sqlite | EngineKind::LibSql)
                && col.is_primary_key
                && col.auto_increment
            {
                def.push_str(" PRIMARY KEY AUTOINCREMENT");
            } else {
                if !col.nullable {
                    def.push_str(" NOT NULL");
                }
                if let Some(default) = &col.default_value
                    && !default.trim().is_empty()
                {
                    def.push_str(&format!(" DEFAULT {default}"));
                }
                if col.is_unique && !col.is_primary_key {
                    def.push_str(" UNIQUE");
                }
                if col.is_primary_key {
                    pks.push(engine.quote_identifier(&col.name));
                }
            }
            lines.push(def);
        }

        if !pks.is_empty() {
            lines.push(format!("    PRIMARY KEY ({})", pks.join(", ")));
        }

        let mut sql = format!("CREATE TABLE {ine}{table_ident} (\n{}\n)", lines.join(",\n"));
        if matches!(engine, EngineKind::ClickHouse) {
            let order_by = if pks.is_empty() {
                "tuple()".to_string()
            } else {
                pks.join(", ")
            };
            sql.push_str(&format!("\nENGINE = MergeTree()\nORDER BY ({order_by})"));
        }
        sql.push(';');
        sql
    }
}

pub fn synthesize_table_ddl(engine: &EngineKind, table: &TableInfo) -> String {
    if let Some(native_ddl) = &table.ddl
        && !native_ddl.trim().is_empty()
    {
        return native_ddl.clone();
    }
    let draft = TableDesignerDraft {
        schema: table.schema.clone(),
        name: table.name.clone(),
        columns: table.columns.clone(),
        if_not_exists: true,
    };
    let mut ddl = draft.build_create_table_sql(engine);
    for idx in &table.indexes {
        let uniq = if idx.unique { "UNIQUE " } else { "" };
        let cols: Vec<String> = idx
            .columns
            .iter()
            .map(|c| engine.quote_identifier(c))
            .collect();
        ddl.push_str(&format!(
            "\n\nCREATE {uniq}INDEX {} ON {} ({});",
            engine.quote_identifier(&idx.name),
            engine.quote_table_ref(table.schema.as_deref(), &table.name),
            cols.join(", ")
        ));
    }
    for fk in &table.foreign_keys {
        ddl.push_str(&format!(
            "\n-- FK {}: {} -> {}({})",
            fk.name,
            fk.column,
            engine.quote_table_ref(fk.ref_schema.as_deref(), &fk.ref_table),
            fk.ref_column
        ));
    }
    ddl
}

pub fn routine_template(engine: &EngineKind, name: &str) -> String {
    match engine {
        EngineKind::PostgreSql => format!(
            "CREATE OR REPLACE PROCEDURE public.{name}(IN p_limit INTEGER DEFAULT 50)\n\
             LANGUAGE plpgsql\n\
             AS $$\n\
             BEGIN\n    \
                 RAISE NOTICE 'Running {name} with limit %', p_limit;\n\
             END;\n\
             $$;"
        ),
        EngineKind::MySql | EngineKind::MariaDb => format!(
            "DELIMITER //\n\
             CREATE PROCEDURE `{name}`(IN p_limit INT)\n\
             BEGIN\n    \
                 SELECT p_limit AS active_limit;\n\
             END //\n\
             DELIMITER ;"
        ),
        EngineKind::SqlServer => format!(
            "CREATE OR ALTER PROCEDURE dbo.{name}\n    \
                 @Limit INT = 50\n\
             AS\n\
             BEGIN\n    \
                 SET NOCOUNT ON;\n    \
                 SELECT TOP (@Limit) * FROM sys.tables;\n\
             END;"
        ),
        EngineKind::DuckDb => format!(
            "CREATE OR REPLACE MACRO {name}(x) AS (x * 2);"
        ),
        _ => format!(
            "-- Views & Triggers template for {}\n\
             CREATE VIEW IF NOT EXISTS {name}_view AS\n\
             SELECT 1 AS ok;",
            engine.display_name()
        ),
    }
}
