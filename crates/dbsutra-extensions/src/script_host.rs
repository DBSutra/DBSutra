use anyhow::{Context, Result};
use directories::ProjectDirs;
use parking_lot::Mutex;
use rhai::{Dynamic, Engine, EvalAltResult, Map, Module, Scope};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use dbsutra_driver_sdk::DriverManifest;

use crate::manifest::{
    CustomCommand, ExtensionManifest, ExtensionSnippet, LoadedExtension, STARTER_EXTENSION_RHAI,
    STARTER_EXTENSION_TOML, UiPreferences,
};
use crate::theme::DBSutraThemeSpec;

#[derive(Default)]
struct SharedExtensionState {
    themes: Vec<DBSutraThemeSpec>,
    snippets: Vec<ExtensionSnippet>,
    commands: Vec<CustomCommand>,
    drivers: Vec<DriverManifest>,
    logs: Vec<String>,
    ui_overrides: Option<UiPreferences>,
}

/// Pure-Rust sandboxed extension runtime backed by Rhai + declarative TOML/JSON + external driver SDK.
pub struct ExtensionHost {
    engine: Mutex<Engine>,
    extensions_dir: PathBuf,
    config_dir: PathBuf,
    loaded: Mutex<Vec<LoadedExtension>>,
    state: Arc<Mutex<SharedExtensionState>>,
}

impl ExtensionHost {
    pub fn new() -> Result<Self> {
        let dirs = ProjectDirs::from("dev", "dbsutra", "DBSutra")
            .context("Could not determine OS application config directory")?;
        let config_dir = dirs.config_dir().to_path_buf();
        let extensions_dir = config_dir.join("extensions");
        fs::create_dir_all(&extensions_dir)?;

        let starter_dir = extensions_dir.join("community-starter");
        if !starter_dir.exists() {
            fs::create_dir_all(&starter_dir)?;
            fs::write(starter_dir.join("extension.toml"), STARTER_EXTENSION_TOML)?;
            fs::write(starter_dir.join("init.rhai"), STARTER_EXTENSION_RHAI)?;
        }

        let state = Arc::new(Mutex::new(SharedExtensionState::default()));
        let engine = Self::create_sandboxed_engine(state.clone());
        let host = Self {
            engine: Mutex::new(engine),
            extensions_dir,
            config_dir,
            loaded: Mutex::new(Vec::new()),
            state,
        };
        host.reload_all()?;
        Ok(host)
    }

    pub fn with_dirs(config_dir: PathBuf, extensions_dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&config_dir)?;
        fs::create_dir_all(&extensions_dir)?;
        let state = Arc::new(Mutex::new(SharedExtensionState::default()));
        let engine = Self::create_sandboxed_engine(state.clone());
        let host = Self {
            engine: Mutex::new(engine),
            extensions_dir,
            config_dir,
            loaded: Mutex::new(Vec::new()),
            state,
        };
        host.reload_all()?;
        Ok(host)
    }

    /// Build a strictly bounded pure-Rust Rhai VM with operation, depth, string, array, and map caps.
    fn create_sandboxed_engine(state: Arc<Mutex<SharedExtensionState>>) -> Engine {
        let mut engine = Engine::new();
        engine.set_max_operations(100_000);
        engine.set_max_expr_depths(32, 32);
        engine.set_max_string_size(1024 * 1024);
        engine.set_max_array_size(4096);
        engine.set_max_map_size(1024);

        let mut module = Module::new();
        module.set_native_fn("version", || Ok(env!("CARGO_PKG_VERSION").to_string()));

        let state_log = state.clone();
        module.set_native_fn("log", move |msg: &str| {
            state_log.lock().logs.push(msg.to_string());
            Ok(())
        });

        let state_theme = state.clone();
        module.set_native_fn("register_theme", move |tbl: Map| {
            let mut spec = DBSutraThemeSpec::darcula();
            if let Some(b) = tbl.get("is_dark").and_then(|v| v.as_bool().ok()) {
                spec.is_dark = b;
            }
            apply_str_field(&tbl, "id", &mut spec.id);
            apply_str_field(&tbl, "name", &mut spec.name);
            apply_str_field(&tbl, "author", &mut spec.author);
            apply_str_field(&tbl, "bg_base", &mut spec.bg_base);
            apply_str_field(&tbl, "bg_sidebar", &mut spec.bg_sidebar);
            apply_str_field(&tbl, "bg_surface", &mut spec.bg_surface);
            apply_str_field(&tbl, "bg_elevated", &mut spec.bg_elevated);
            apply_str_field(&tbl, "bg_header", &mut spec.bg_header);
            apply_str_field(&tbl, "bg_row_alt", &mut spec.bg_row_alt);
            apply_str_field(&tbl, "border", &mut spec.border);
            apply_str_field(&tbl, "accent", &mut spec.accent);
            apply_str_field(&tbl, "accent_muted", &mut spec.accent_muted);
            apply_str_field(&tbl, "text_primary", &mut spec.text_primary);
            apply_str_field(&tbl, "text_secondary", &mut spec.text_secondary);
            apply_str_field(&tbl, "text_muted", &mut spec.text_muted);
            apply_str_field(&tbl, "selection_bg", &mut spec.selection_bg);
            apply_str_field(&tbl, "selection_border", &mut spec.selection_border);
            apply_str_field(&tbl, "modified_cell_bg", &mut spec.modified_cell_bg);
            apply_str_field(&tbl, "deleted_row_bg", &mut spec.deleted_row_bg);
            apply_str_field(&tbl, "inserted_row_bg", &mut spec.inserted_row_bg);
            apply_str_field(&tbl, "null_badge_bg", &mut spec.null_badge_bg);
            apply_str_field(&tbl, "success", &mut spec.success);
            apply_str_field(&tbl, "warning", &mut spec.warning);
            apply_str_field(&tbl, "danger", &mut spec.danger);

            let mut guard = state_theme.lock();
            if let Some(existing) = guard.themes.iter_mut().find(|t| t.id == spec.id) {
                *existing = spec;
            } else {
                guard.themes.push(spec);
            }
            Ok(())
        });

        let state_snip = state.clone();
        module.set_native_fn("register_snippet", move |dialect: &str, tbl: Map| {
            let trigger = required_str(&tbl, "trigger")?;
            let label = required_str(&tbl, "label")?;
            let body = required_str(&tbl, "body")?;
            state_snip.lock().snippets.push(ExtensionSnippet {
                dialect: dialect.to_string(),
                trigger,
                label,
                body,
            });
            Ok(())
        });

        let state_cmd = state.clone();
        module.set_native_fn("register_command", move |tbl: Map| {
            let id = required_str(&tbl, "id")?;
            let title = required_str(&tbl, "title")?;
            let category = optional_str(&tbl, "category").unwrap_or_else(|| "Extension".to_string());
            let sql_template = optional_str(&tbl, "sql_template");
            state_cmd.lock().commands.push(CustomCommand {
                id,
                title,
                category,
                sql_template,
                has_script_handler: false,
            });
            Ok(())
        });

        let state_ui = state;
        module.set_native_fn("ui_set_defaults", move |tbl: Map| {
            let mut prefs = UiPreferences::default();
            if let Some(t) = optional_str(&tbl, "theme") {
                prefs.active_theme_id = t;
            }
            if let Some(fs) = numeric_f32(&tbl, "font_size") {
                prefs.editor_font_size = fs.clamp(10.0, 24.0);
            }
            if let Some(rh) = numeric_f32(&tbl, "row_height") {
                prefs.grid_row_height = rh.clamp(22.0, 48.0);
            }
            if let Some(ps) = tbl.get("page_size").and_then(|v| v.as_int().ok()) {
                prefs.page_size = (ps.max(1) as usize).clamp(50, 5000);
            }
            state_ui.lock().ui_overrides = Some(prefs);
            Ok(())
        });

        engine.register_static_module("dbsutra", module.into());
        engine
    }

    pub fn extensions_dir(&self) -> &Path {
        &self.extensions_dir
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn reload_all(&self) -> Result<()> {
        {
            let mut st = self.state.lock();
            st.themes = DBSutraThemeSpec::builtins();
            st.snippets.clear();
            st.commands.clear();
            st.drivers.clear();
            st.logs.clear();
            st.ui_overrides = None;
        }

        let engine = Self::create_sandboxed_engine(self.state.clone());
        let mut loaded_list = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.extensions_dir) {
            let mut paths: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|v| v.path()))
                .filter(|p| p.is_dir())
                .collect();
            paths.sort();

            for dir in paths {
                let manifest_path = dir.join("extension.toml");
                if !manifest_path.exists() {
                    continue;
                }
                let raw = fs::read_to_string(&manifest_path)?;
                let manifest: ExtensionManifest = match toml::from_str(&raw) {
                    Ok(m) => m,
                    Err(err) => {
                        self.state.lock().logs.push(format!(
                            "Manifest parse error in {}: {err}",
                            manifest_path.display()
                        ));
                        continue;
                    }
                };

                let mut status = if manifest.enabled {
                    "Active".to_string()
                } else {
                    "Disabled".to_string()
                };

                if manifest.enabled {
                    for snip in &manifest.snippets {
                        self.state.lock().snippets.push(snip.clone());
                    }
                    if let Some(driver) = &manifest.driver {
                        self.state.lock().drivers.push(driver.clone());
                    }
                    if let Some(theme_file) = &manifest.theme_file {
                        let tpath = dir.join(theme_file);
                        if let Ok(json_raw) = fs::read_to_string(&tpath)
                            && let Ok(spec) = serde_json::from_str::<DBSutraThemeSpec>(&json_raw)
                        {
                            self.register_or_replace_theme(spec);
                        }
                    }
                    if let Some(entry_script) = &manifest.entry_script {
                        let spath = dir.join(entry_script);
                        if let Ok(code) = fs::read_to_string(&spath) {
                            let mut scope = Scope::new();
                            if let Err(err) = engine.run_with_scope(&mut scope, &code) {
                                status = format!("Rhai Error: {err}");
                                self.state.lock().logs.push(status.clone());
                            }
                        }
                    }
                }

                loaded_list.push(LoadedExtension {
                    manifest,
                    root_dir: Some(dir),
                    status,
                    is_builtin: false,
                });
            }
        }

        *self.engine.lock() = engine;
        *self.loaded.lock() = loaded_list;
        Ok(())
    }

    pub fn eval_script(&self, script: &str) -> Result<String> {
        let engine = self.engine.lock();
        let before_logs = self.state.lock().logs.len();
        let mut scope = Scope::new();
        let val: Dynamic = engine
            .eval_with_scope::<Dynamic>(&mut scope, script)
            .map_err(|e| anyhow::anyhow!("Rhai execution error: {e}"))?;
        let after_logs: Vec<String> = self.state.lock().logs[before_logs..].to_vec();

        let mut out = Vec::new();
        out.extend(after_logs);
        if !val.is_unit() {
            out.push(val.to_string());
        }
        if out.is_empty() {
            out.push("Rhai script evaluated cleanly ()".to_string());
        }
        Ok(out.join("\n"))
    }

    pub fn themes(&self) -> Vec<DBSutraThemeSpec> {
        self.state.lock().themes.clone()
    }

    pub fn theme_by_id(&self, id: &str) -> DBSutraThemeSpec {
        let canonical = DBSutraThemeSpec::canonical_id(id);
        let guard = self.state.lock();
        guard
            .themes
            .iter()
            .find(|t| t.id == id || t.id == canonical)
            .cloned()
            .unwrap_or_else(DBSutraThemeSpec::modern_dark)
    }

    pub fn snippets_for_autocomplete(&self) -> Vec<(String, String, String)> {
        self.state
            .lock()
            .snippets
            .iter()
            .map(|s| (s.trigger.clone(), s.label.clone(), s.body.clone()))
            .collect()
    }

    pub fn commands(&self) -> Vec<CustomCommand> {
        self.state.lock().commands.clone()
    }

    pub fn external_drivers(&self) -> Vec<DriverManifest> {
        self.state.lock().drivers.clone()
    }

    pub fn loaded_extensions(&self) -> Vec<LoadedExtension> {
        self.loaded.lock().clone()
    }

    pub fn logs(&self) -> Vec<String> {
        self.state.lock().logs.clone()
    }

    pub fn set_extension_enabled(&self, ext_id: &str, enabled: bool) -> Result<()> {
        let target_dir = {
            let loaded = self.loaded.lock();
            loaded
                .iter()
                .find(|e| e.manifest.id == ext_id)
                .and_then(|e| e.root_dir.clone())
        };
        if let Some(dir) = target_dir {
            let manifest_path = dir.join("extension.toml");
            let raw = fs::read_to_string(&manifest_path)?;
            let mut manifest: ExtensionManifest = toml::from_str(&raw)?;
            manifest.enabled = enabled;
            fs::write(&manifest_path, toml::to_string_pretty(&manifest)?)?;
            self.reload_all()?;
        }
        Ok(())
    }

    pub fn load_preferences(&self) -> UiPreferences {
        let path = self.config_dir.join("preferences.json");
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(mut prefs) = serde_json::from_str::<UiPreferences>(&raw)
        {
            if prefs.ui_font_family.trim().is_empty() {
                prefs.ui_font_family = ".SystemUIFont".to_string();
            }
            if matches!(
                prefs.mono_font_family.as_str(),
                "Menlo" | "Consolas" | "DejaVu Sans Mono" | "SF Mono" | "Cascadia Code" | ""
            ) {
                prefs.mono_font_family = "JetBrains Mono".to_string();
            }
            return prefs;
        }
        self.state
            .lock()
            .ui_overrides
            .clone()
            .unwrap_or_default()
    }

    pub fn save_preferences(&self, prefs: &UiPreferences) -> Result<()> {
        let path = self.config_dir.join("preferences.json");
        fs::write(path, serde_json::to_string_pretty(prefs)?)?;
        Ok(())
    }

    pub fn load_keymap(&self) -> crate::KeymapConfig {
        let path = self.config_dir.join("keymap.json");
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(mut km) = serde_json::from_str::<crate::KeymapConfig>(&raw)
        {
            km.ensure_defaults();
            if km.sanitize() {
                if let Ok(pretty) = serde_json::to_string_pretty(&km) {
                    let _ = fs::write(&path, pretty);
                }
            }
            return km;
        }
        crate::KeymapConfig::default()
    }

    pub fn save_keymap(&self, keymap: &crate::KeymapConfig) -> Result<()> {
        let path = self.config_dir.join("keymap.json");
        fs::write(path, serde_json::to_string_pretty(keymap)?)?;
        Ok(())
    }

    pub fn save_custom_theme(&self, spec: &DBSutraThemeSpec) -> Result<PathBuf> {
        let slug: String = spec
            .id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let dir = self.extensions_dir.join(format!("theme-{slug}"));
        fs::create_dir_all(&dir)?;

        let manifest = ExtensionManifest {
            id: format!("dbsutra.theme.{slug}"),
            name: spec.name.clone(),
            version: "1.0.0".to_string(),
            author: spec.author.clone(),
            description: "Custom theme created in DBSutra Theme Studio.".to_string(),
            kind: crate::manifest::ExtensionKind::Theme,
            enabled: true,
            entry_script: None,
            theme_file: Some("theme.json".to_string()),
            driver: None,
            snippets: Vec::new(),
        };
        fs::write(dir.join("extension.toml"), toml::to_string_pretty(&manifest)?)?;
        fs::write(dir.join("theme.json"), serde_json::to_string_pretty(spec)?)?;
        self.reload_all()?;
        Ok(dir)
    }

    fn register_or_replace_theme(&self, spec: DBSutraThemeSpec) {
        let mut guard = self.state.lock();
        if let Some(existing) = guard.themes.iter_mut().find(|t| t.id == spec.id) {
            *existing = spec;
        } else {
            guard.themes.push(spec);
        }
    }
}

fn optional_str(tbl: &Map, key: &str) -> Option<String> {
    tbl.get(key)
        .and_then(|v| v.clone().into_immutable_string().ok())
        .map(|s| s.to_string())
}

fn required_str(tbl: &Map, key: &str) -> std::result::Result<String, Box<EvalAltResult>> {
    optional_str(tbl, key).ok_or_else(|| format!("missing string field '{key}'").into())
}

fn apply_str_field(tbl: &Map, key: &str, dest: &mut String) {
    if let Some(v) = optional_str(tbl, key) {
        *dest = v;
    }
}

fn numeric_f32(tbl: &Map, key: &str) -> Option<f32> {
    let val = tbl.get(key)?;
    val.as_float()
        .ok()
        .map(|f| f as f32)
        .or_else(|| val.as_int().ok().map(|i| i as f32))
}
