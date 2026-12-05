pub mod keymap;
pub mod manifest;
pub mod script_host;
pub mod theme;

pub use keymap::*;
pub use manifest::*;
pub use script_host::*;
pub use theme::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rhai_extension_host_registers_themes_snippets_and_commands() {
        let tmp = std::env::temp_dir().join(format!("dbsutra-ext-test-{}", std::process::id()));
        let cfg = tmp.join("cfg");
        let ext = tmp.join("ext");
        let starter = ext.join("starter");
        std::fs::create_dir_all(&starter).unwrap();
        std::fs::write(starter.join("extension.toml"), STARTER_EXTENSION_TOML).unwrap();
        std::fs::write(starter.join("init.rhai"), STARTER_EXTENSION_RHAI).unwrap();

        let host = ExtensionHost::with_dirs(cfg, ext).expect("extension host");
        assert!(host.themes().iter().any(|t| t.id == "emerald-aurora"));
        assert!(
            host.snippets_for_autocomplete()
                .iter()
                .any(|(trig, _, _)| trig == "pg_locks")
        );
        assert!(
            host.commands()
                .iter()
                .any(|c| c.id == "script.explain_slow_query")
        );

        let eval_out = host
            .eval_script("dbsutra::log(\"hello from pure rust\"); 21 * 2")
            .expect("eval rhai");
        assert!(eval_out.contains("hello from pure rust"));
        assert!(eval_out.contains("42"));

        let mut km = host.load_keymap();
        assert!(km.matches_action("search_everywhere", "k", true, false, false));
        km.set_binding("search_everywhere", "Mod+Shift+P".to_string());
        host.save_keymap(&km).expect("save keymap");
        let reloaded = host.load_keymap();
        assert!(reloaded.matches_action("search_everywhere", "p", true, true, false));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
