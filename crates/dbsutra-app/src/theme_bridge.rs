use gpui::{App, Hsla, Keystroke, Rgba, SharedString, Window, WindowBackgroundAppearance, px};
use dbsutra_extensions::{KeymapConfig, UiPreferences, DBSutraThemeSpec, parse_hex_color_rgba};
use dbsutra_ui::{Theme, ThemeMode, scroll::ScrollbarShow};

/// Global live keymap synced from `ExtensionHost` so every panel & grid
/// honors user-customized keyboard shortcuts and renders accurate hints.
#[derive(Clone, Debug, Default)]
pub struct GlobalKeymap(pub KeymapConfig);

impl gpui::Global for GlobalKeymap {}

pub fn primary_mod_held(mods: gpui::Modifiers) -> bool {
    if cfg!(target_os = "macos") {
        mods.platform
    } else {
        mods.control
    }
}

pub fn shortcut_matches(cx: &App, action_id: &str, keystroke: &Keystroke) -> bool {
    let keymap = cx
        .try_global::<GlobalKeymap>()
        .map(|g| &g.0);
    let mod_down = primary_mod_held(keystroke.modifiers);
    match keymap {
        Some(km) => km.matches_action_with_ctrl(
            action_id,
            keystroke.key.as_str(),
            mod_down,
            keystroke.modifiers.control,
            keystroke.modifiers.shift,
            keystroke.modifiers.alt,
        ),
        None => KeymapConfig::default().matches_action_with_ctrl(
            action_id,
            keystroke.key.as_str(),
            mod_down,
            keystroke.modifiers.control,
            keystroke.modifiers.shift,
            keystroke.modifiers.alt,
        ),
    }
}

pub fn shortcut_label(cx: &App, action_id: &str) -> String {
    cx.try_global::<GlobalKeymap>()
        .map(|g| g.0.display_for(action_id))
        .unwrap_or_else(|| KeymapConfig::default().display_for(action_id))
}

#[inline]
pub fn r_xs(cx: &App) -> gpui::Pixels {
    dbsutra_ui::ActiveTheme::theme(cx).radius * 0.45
}

#[inline]
pub fn r_sm(cx: &App) -> gpui::Pixels {
    dbsutra_ui::ActiveTheme::theme(cx).radius * 0.67
}

#[inline]
pub fn r_md(cx: &App) -> gpui::Pixels {
    dbsutra_ui::ActiveTheme::theme(cx).radius
}

#[inline]
pub fn r_lg(cx: &App) -> gpui::Pixels {
    dbsutra_ui::ActiveTheme::theme(cx).radius * 1.4
}

#[inline]
pub fn r_pill(cx: &App) -> gpui::Pixels {
    let base = dbsutra_ui::ActiveTheme::theme(cx).radius;
    if base <= px(0.1) { px(0.0) } else { px(999.0) }
}

#[derive(Clone, Debug)]
pub struct ResolvedDBSutraTheme {
    pub bg_base: Hsla,
    pub bg_sidebar: Hsla,
    pub bg_surface: Hsla,
    pub bg_elevated: Hsla,
    pub bg_header: Hsla,
    #[allow(dead_code)]
    pub bg_row_alt: Hsla,
    pub border: Hsla,
    pub accent: Hsla,
    pub accent_muted: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub selection_bg: Hsla,
    pub selection_border: Hsla,
    pub modified_cell_bg: Hsla,
    pub deleted_row_bg: Hsla,
    pub inserted_row_bg: Hsla,
    pub null_badge_bg: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
}

pub fn window_background_for_prefs(prefs: &UiPreferences) -> WindowBackgroundAppearance {
    if prefs.window_backdrop == "vibrant" {
        WindowBackgroundAppearance::Blurred
    } else if prefs.background_opacity < 0.995
        || prefs.window_blur_radius > 0.5
        || matches!(prefs.window_backdrop.as_str(), "transparent" | "blurred")
    {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

pub fn sync_window_backdrop(window: &Window, prefs: &UiPreferences) {
    let appearance = window_background_for_prefs(prefs);
    window.set_background_appearance(appearance);

    #[cfg(target_os = "macos")]
    {
        let radius = if appearance == WindowBackgroundAppearance::Opaque {
            0
        } else {
            (prefs.window_blur_radius.round() as i64).clamp(0, 80)
        };
        apply_macos_cgs_blur(window, radius);
    }
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
fn apply_macos_cgs_blur(window: &Window, radius: i64) {
    use objc::{msg_send, runtime::Object, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGSMainConnectionID() -> *mut c_void;
        fn CGSSetWindowBackgroundBlurRadius(
            connection_id: *mut c_void,
            window_id: isize,
            radius: i64,
        ) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return;
    };
    let ns_view = appkit.ns_view.as_ptr() as *mut Object;
    if ns_view.is_null() {
        return;
    }
    unsafe {
        let ns_win: *mut Object = msg_send![ns_view, window];
        if ns_win.is_null() {
            return;
        }
        let win_num: isize = msg_send![ns_win, windowNumber];
        if win_num > 0 {
            let conn = CGSMainConnectionID();
            if !conn.is_null() {
                CGSSetWindowBackgroundBlurRadius(conn, win_num, radius);
            }
        }
    }
}

#[inline]
fn with_opacity(mut c: Hsla, opacity: f32) -> Hsla {
    c.a = (c.a * opacity).clamp(0.0, 1.0);
    c
}

impl ResolvedDBSutraTheme {
    pub fn from_spec_with_opacity(spec: DBSutraThemeSpec, bg_opacity: f32) -> Self {
        let base_alpha = bg_opacity.clamp(0.0, 1.0);
        // Proportional scaling so lowering opacity to 0% yields full clear transparency,
        // while keeping headers/sidebar subtly distinguishable over wallpaper.
        let chrome_alpha = (base_alpha * 1.18).clamp(0.0, 1.0);
        let surface_alpha = (base_alpha * 1.08).clamp(0.0, 1.0);
        let elevated_alpha = if base_alpha >= 0.995 {
            1.0
        } else {
            (base_alpha * 1.12).clamp(0.16, 0.96)
        };
        Self {
            bg_base: with_opacity(hex_hsla(&spec.bg_base), base_alpha),
            bg_sidebar: with_opacity(hex_hsla(&spec.bg_sidebar), chrome_alpha),
            bg_surface: with_opacity(hex_hsla(&spec.bg_surface), surface_alpha),
            bg_elevated: with_opacity(hex_hsla(&spec.bg_elevated), elevated_alpha),
            bg_header: with_opacity(hex_hsla(&spec.bg_header), chrome_alpha),
            bg_row_alt: with_opacity(hex_hsla(&spec.bg_row_alt), base_alpha),
            border: hex_hsla(&spec.border),
            accent: hex_hsla(&spec.accent),
            accent_muted: hex_hsla(&spec.accent_muted),
            text_primary: hex_hsla(&spec.text_primary),
            text_secondary: hex_hsla(&spec.text_secondary),
            text_muted: hex_hsla(&spec.text_muted),
            selection_bg: hex_hsla(&spec.selection_bg),
            selection_border: hex_hsla(&spec.selection_border),
            modified_cell_bg: hex_hsla(&spec.modified_cell_bg),
            deleted_row_bg: hex_hsla(&spec.deleted_row_bg),
            inserted_row_bg: hex_hsla(&spec.inserted_row_bg),
            null_badge_bg: hex_hsla(&spec.null_badge_bg),
            success: hex_hsla(&spec.success),
            warning: hex_hsla(&spec.warning),
            danger: hex_hsla(&spec.danger),
        }
    }
}

pub fn hex_hsla(hex: &str) -> Hsla {
    if let Some((r, g, b, a)) = parse_hex_color_rgba(hex) {
        Hsla::from(Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: f32::from(a) / 255.0,
        })
    } else {
        Hsla::from(Rgba {
            r: 0.12,
            g: 0.13,
            b: 0.15,
            a: 1.0,
        })
    }
}

pub fn apply_theme_and_prefs(spec: &DBSutraThemeSpec, prefs: &UiPreferences, cx: &mut App) {
    let resolved = ResolvedDBSutraTheme::from_spec_with_opacity(spec.clone(), prefs.background_opacity);
    let mode = if spec.is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    Theme::change(mode, None, cx);
    {
        let theme = Theme::global_mut(cx);
        theme.font_family = SharedString::from(prefs.ui_font_family.clone());
        theme.font_size = px(prefs.ui_font_size);
        theme.mono_font_family = SharedString::from(prefs.mono_font_family.clone());
        theme.mono_font_size = px(prefs.editor_font_size);
        theme.radius = px(prefs.border_radius);
        theme.radius_lg = if prefs.border_radius <= 0.1 {
            px(0.0)
        } else {
            px((prefs.border_radius * 1.4).min(20.0))
        };
        theme.panel_gap = px(prefs.panel_gap);
        theme.panel_radius = px(prefs.border_radius);
        theme.show_focus_indicator = prefs.show_focus_indicator;
        theme.focus_border_width = px(prefs.focus_border_width);
        theme.scrollbar_show = ScrollbarShow::Hover;
        theme.shadow = spec.is_dark;

        theme.colors.background = resolved.bg_base;
        theme.colors.foreground = resolved.text_primary;
        theme.colors.border = resolved.border;
        theme.colors.input = resolved.border;
        theme.colors.ring = resolved.accent;
        theme.colors.accent = resolved.accent;
        theme.colors.accent_foreground = hex_hsla("#FFFFFF");
        theme.colors.primary = resolved.accent;
        theme.colors.primary_hover = resolved.selection_border;
        theme.colors.primary_active = resolved.selection_bg;
        theme.colors.primary_foreground = hex_hsla("#FFFFFF");
        theme.colors.secondary = resolved.bg_elevated;
        theme.colors.secondary_hover = resolved.bg_header;
        theme.colors.secondary_foreground = resolved.text_primary;
        theme.colors.muted = resolved.bg_surface;
        theme.colors.muted_foreground = resolved.text_muted;
        theme.colors.popover = resolved.bg_elevated;
        theme.colors.popover_foreground = resolved.text_primary;
        theme.colors.sidebar = resolved.bg_sidebar;
        theme.colors.sidebar_border = resolved.border;
        theme.colors.sidebar_foreground = resolved.text_secondary;
        theme.colors.sidebar_accent = resolved.accent_muted;
        theme.colors.sidebar_accent_foreground = resolved.text_primary;
        theme.colors.title_bar = resolved.bg_sidebar;
        theme.colors.title_bar_border = resolved.border;
        theme.colors.tab_bar = resolved.bg_header;
        theme.colors.tab = resolved.bg_header;
        theme.colors.tab_active = resolved.bg_base;
        theme.colors.tab_foreground = resolved.text_muted;
        theme.colors.tab_active_foreground = resolved.text_primary;
        theme.colors.list = resolved.bg_surface;
        theme.colors.list_hover = resolved.bg_elevated;
        theme.colors.list_active = resolved.selection_bg;
        theme.colors.list_active_border = resolved.selection_border;
        theme.colors.selection = resolved.selection_bg;
        theme.colors.success = resolved.success;
        theme.colors.warning = resolved.warning;
        theme.colors.danger = resolved.danger;
        theme.colors.slider_bar = resolved.accent;
        theme.colors.slider_thumb = resolved.text_primary;
        theme.colors.drag_border = resolved.accent;
        theme.colors.drop_target = Hsla {
            a: 0.16,
            ..resolved.accent
        };
        std::sync::Arc::make_mut(&mut theme.highlight_theme).style.editor_background = None;
    }
    cx.refresh_windows();
}
