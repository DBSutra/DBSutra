#![allow(unexpected_cfgs)]

mod app_menus;
mod completion;
mod data_grid;
mod modals;
mod panels;
mod structured_viewer;
mod theme_bridge;
mod workspace;

use gpui::{AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
use std::sync::Arc;
use dbsutra_drivers::ConnectionManager;
use dbsutra_extensions::ExtensionHost;
use dbsutra_ui::{Root, TitleBar};
use dbsutra_ui_assets::Assets;

use crate::workspace::DBSutraWorkspace;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "dbsutra=info,warn".into()),
        )
        .init();

    let manager = Arc::new(
        ConnectionManager::new().expect("Failed initializing DBSutra async database runtime"),
    );
    let extensions = Arc::new(
        ExtensionHost::new().expect("Failed initializing DBSutra Pure-Rust Extension host"),
    );

    Application::new().with_assets(Assets).run(move |cx| {
        if let Err(err) = cx.text_system().add_fonts(Assets::bundled_fonts()) {
            tracing::warn!("Failed registering DBSutra bundled native fonts: {err:#}");
        }
        dbsutra_ui::init(cx);
        app_menus::register_app_menus_and_hints(cx);

        let initial_prefs = extensions.load_preferences();
        let initial_backdrop = theme_bridge::window_background_for_prefs(&initial_prefs);

        let bounds = Bounds::centered(None, size(px(1420.0), px(900.0)), cx);
        let mut opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitleBar::title_bar_options()),
            window_background: initial_backdrop,
            ..Default::default()
        };
        opts.window_min_size = Some(size(px(960.0), px(600.0)));

        let mgr = manager.clone();
        let ext = extensions.clone();

        cx.open_window(opts, |window, cx| {
            let view = cx.new(|cx| DBSutraWorkspace::new(mgr, ext, window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        })
        .expect("Failed opening DBSutra main window");
    });
}
