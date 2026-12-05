use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBSutraThemeSpec {
    pub id: String,
    pub name: String,
    pub author: String,
    pub is_dark: bool,
    pub bg_base: String,
    pub bg_sidebar: String,
    pub bg_surface: String,
    pub bg_elevated: String,
    pub bg_header: String,
    pub bg_row_alt: String,
    pub border: String,
    pub accent: String,
    pub accent_muted: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub selection_bg: String,
    pub selection_border: String,
    pub modified_cell_bg: String,
    pub deleted_row_bg: String,
    pub inserted_row_bg: String,
    pub null_badge_bg: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
}

impl DBSutraThemeSpec {
    pub fn builtins() -> Vec<Self> {
        vec![
            // Dark themes
            Self::vscode_modern_dark(),
            Self::darcula(),
            Self::islands_dark(),
            Self::one_dark_pro(),
            Self::dracula_vivid(),
            Self::tokyo_night(),
            Self::catppuccin_mocha(),
            Self::nord_frost(),
            // Light themes
            Self::vscode_modern_light(),
            Self::intellij_light(),
            Self::dbeaver_light(),
            Self::github_light(),
            Self::solarized_light(),
            // High contrast accessibility themes
            Self::high_contrast(),
            Self::high_contrast_amber(),
            Self::high_contrast_light(),
        ]
    }

    pub fn vscode_modern_dark() -> Self {
        Self {
            id: "vscode-modern-dark".into(),
            name: "VS Code Modern Dark".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#1F1F1F".into(),
            bg_sidebar: "#181818".into(),
            bg_surface: "#232326".into(),
            bg_elevated: "#2B2B2B".into(),
            bg_header: "#181818".into(),
            bg_row_alt: "#232325".into(),
            border: "#2E2E2E".into(),
            accent: "#0078D4".into(),
            accent_muted: "#1A3A54".into(),
            text_primary: "#CCCCCC".into(),
            text_secondary: "#9D9D9D".into(),
            text_muted: "#6E7681".into(),
            selection_bg: "#04395E".into(),
            selection_border: "#3794FF".into(),
            modified_cell_bg: "#3B2F15".into(),
            deleted_row_bg: "#421E22".into(),
            inserted_row_bg: "#193625".into(),
            null_badge_bg: "#2B2D30".into(),
            success: "#4EC9B0".into(),
            warning: "#CCA700".into(),
            danger: "#F14C4C".into(),
        }
    }

    pub fn darcula() -> Self {
        Self {
            id: "dbsutra-darcula".into(),
            name: "DBSutra Darcula (DataGrip)".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#1E1F22".into(),
            bg_sidebar: "#2B2D30".into(),
            bg_surface: "#23252A".into(),
            bg_elevated: "#313338".into(),
            bg_header: "#2B2D30".into(),
            bg_row_alt: "#24262A".into(),
            border: "#393B40".into(),
            accent: "#3574F0".into(),
            accent_muted: "#263859".into(),
            text_primary: "#DFE1E5".into(),
            text_secondary: "#BCBEC4".into(),
            text_muted: "#6F737A".into(),
            selection_bg: "#214283".into(),
            selection_border: "#548AF7".into(),
            modified_cell_bg: "#423318".into(),
            deleted_row_bg: "#472024".into(),
            inserted_row_bg: "#1D3C27".into(),
            null_badge_bg: "#32343A".into(),
            success: "#57965C".into(),
            warning: "#E0A84B".into(),
            danger: "#DB5860".into(),
        }
    }

    pub fn dbeaver_light() -> Self {
        Self {
            id: "dbeaver-light".into(),
            name: "DBeaver Crisp Light".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FFFFFF".into(),
            bg_sidebar: "#ECEEF2".into(),
            bg_surface: "#FFFFFF".into(),
            bg_elevated: "#E4E7ED".into(),
            bg_header: "#EAECEF".into(),
            bg_row_alt: "#F8F9FB".into(),
            border: "#DFE1E5".into(),
            accent: "#2962FF".into(),
            accent_muted: "#D6E2FF".into(),
            text_primary: "#1E1F22".into(),
            text_secondary: "#4E5157".into(),
            text_muted: "#8C919B".into(),
            selection_bg: "#D2E3FC".into(),
            selection_border: "#1A73E8".into(),
            modified_cell_bg: "#FFF3CD".into(),
            deleted_row_bg: "#FDE2E1".into(),
            inserted_row_bg: "#DCFCE7".into(),
            null_badge_bg: "#ECEDF0".into(),
            success: "#1F883D".into(),
            warning: "#C67C00".into(),
            danger: "#CF222E".into(),
        }
    }

    pub fn islands_dark() -> Self {
        Self {
            id: "islands-dark".into(),
            name: "JetBrains Islands Dark".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#141619".into(),
            bg_sidebar: "#191B1F".into(),
            bg_surface: "#1C1E22".into(),
            bg_elevated: "#25282E".into(),
            bg_header: "#1B1D22".into(),
            bg_row_alt: "#181A1E".into(),
            border: "#2D3038".into(),
            accent: "#4C8DF6".into(),
            accent_muted: "#223454".into(),
            text_primary: "#E6E8EC".into(),
            text_secondary: "#B4B8C2".into(),
            text_muted: "#6B7280".into(),
            selection_bg: "#234073".into(),
            selection_border: "#639BFF".into(),
            modified_cell_bg: "#3E2F15".into(),
            deleted_row_bg: "#421D21".into(),
            inserted_row_bg: "#193823".into(),
            null_badge_bg: "#272A31".into(),
            success: "#4ADE80".into(),
            warning: "#FBBF24".into(),
            danger: "#F87171".into(),
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            id: "tokyo-night".into(),
            name: "Tokyo Night".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#1A1B26".into(),
            bg_sidebar: "#16161E".into(),
            bg_surface: "#1F2335".into(),
            bg_elevated: "#292E42".into(),
            bg_header: "#1F2335".into(),
            bg_row_alt: "#1D202F".into(),
            border: "#2F3549".into(),
            accent: "#7AA2F7".into(),
            accent_muted: "#283457".into(),
            text_primary: "#C0CAF5".into(),
            text_secondary: "#A9B1D6".into(),
            text_muted: "#565F89".into(),
            selection_bg: "#2E3C64".into(),
            selection_border: "#7AA2F7".into(),
            modified_cell_bg: "#3B3120".into(),
            deleted_row_bg: "#3E222B".into(),
            inserted_row_bg: "#1E3A2F".into(),
            null_badge_bg: "#24283B".into(),
            success: "#9ECE6A".into(),
            warning: "#E0AF68".into(),
            danger: "#F7768E".into(),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            id: "catppuccin-mocha".into(),
            name: "Catppuccin Mocha".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#1E1E2E".into(),
            bg_sidebar: "#181825".into(),
            bg_surface: "#242437".into(),
            bg_elevated: "#313244".into(),
            bg_header: "#232334".into(),
            bg_row_alt: "#212133".into(),
            border: "#45475A".into(),
            accent: "#89B4FA".into(),
            accent_muted: "#2A3654".into(),
            text_primary: "#CDD6F4".into(),
            text_secondary: "#BAC2DE".into(),
            text_muted: "#6C7086".into(),
            selection_bg: "#31426A".into(),
            selection_border: "#89B4FA".into(),
            modified_cell_bg: "#3F3524".into(),
            deleted_row_bg: "#422430".into(),
            inserted_row_bg: "#213A30".into(),
            null_badge_bg: "#313244".into(),
            success: "#A6E3A1".into(),
            warning: "#F9E2AF".into(),
            danger: "#F38BA8".into(),
        }
    }

    pub fn nord_frost() -> Self {
        Self {
            id: "nord-frost".into(),
            name: "Nord Frost".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#2E3440".into(),
            bg_sidebar: "#272C36".into(),
            bg_surface: "#3B4252".into(),
            bg_elevated: "#434C5E".into(),
            bg_header: "#353C4A".into(),
            bg_row_alt: "#323846".into(),
            border: "#4C566A".into(),
            accent: "#88C0D0".into(),
            accent_muted: "#324956".into(),
            text_primary: "#ECEFF4".into(),
            text_secondary: "#D8DEE9".into(),
            text_muted: "#818FA6".into(),
            selection_bg: "#3C5368".into(),
            selection_border: "#88C0D0".into(),
            modified_cell_bg: "#4A412C".into(),
            deleted_row_bg: "#4D2C32".into(),
            inserted_row_bg: "#2C4538".into(),
            null_badge_bg: "#434C5E".into(),
            success: "#A3BE8C".into(),
            warning: "#EBCB8B".into(),
            danger: "#BF616A".into(),
        }
    }

    pub fn high_contrast() -> Self {
        Self {
            id: "high-contrast".into(),
            name: "High Contrast Accessibility".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#000000".into(),
            bg_sidebar: "#0A0A0A".into(),
            bg_surface: "#121212".into(),
            bg_elevated: "#1F1F1F".into(),
            bg_header: "#141414".into(),
            bg_row_alt: "#0C0C0C".into(),
            border: "#5C5C5C".into(),
            accent: "#38BDF8".into(),
            accent_muted: "#0C4A6E".into(),
            text_primary: "#FFFFFF".into(),
            text_secondary: "#E5E7EB".into(),
            text_muted: "#9CA3AF".into(),
            selection_bg: "#075985".into(),
            selection_border: "#7DD3FC".into(),
            modified_cell_bg: "#422006".into(),
            deleted_row_bg: "#450A0A".into(),
            inserted_row_bg: "#052E16".into(),
            null_badge_bg: "#262626".into(),
            success: "#22C55E".into(),
            warning: "#FACC15".into(),
            danger: "#EF4444".into(),
        }
    }

    pub fn vscode_modern_light() -> Self {
        Self {
            id: "vscode-modern-light".into(),
            name: "VS Code Modern Light".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FFFFFF".into(),
            bg_sidebar: "#F3F3F3".into(),
            bg_surface: "#F8F8F8".into(),
            bg_elevated: "#FFFFFF".into(),
            bg_header: "#ECECEE".into(),
            bg_row_alt: "#F7F8FA".into(),
            border: "#DCDFE4".into(),
            accent: "#005FB8".into(),
            accent_muted: "#DDEAFB".into(),
            text_primary: "#1F2328".into(),
            text_secondary: "#4D5560".into(),
            text_muted: "#76808B".into(),
            selection_bg: "#D4E5FA".into(),
            selection_border: "#005FB8".into(),
            modified_cell_bg: "#FFF4CE".into(),
            deleted_row_bg: "#FDE7E9".into(),
            inserted_row_bg: "#DFF6DD".into(),
            null_badge_bg: "#EAECEF".into(),
            success: "#16825D".into(),
            warning: "#B86B00".into(),
            danger: "#C42B1C".into(),
        }
    }

    pub fn intellij_light() -> Self {
        Self {
            id: "jetbrains-intellij-light".into(),
            name: "JetBrains IntelliJ Light".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FFFFFF".into(),
            bg_sidebar: "#F2F4F8".into(),
            bg_surface: "#F7F8FA".into(),
            bg_elevated: "#FFFFFF".into(),
            bg_header: "#E9ECF2".into(),
            bg_row_alt: "#F7F8FC".into(),
            border: "#D3D7E0".into(),
            accent: "#3574F0".into(),
            accent_muted: "#D8E4FE".into(),
            text_primary: "#1E1F22".into(),
            text_secondary: "#5A5D6B".into(),
            text_muted: "#818594".into(),
            selection_bg: "#D4E2FF".into(),
            selection_border: "#3574F0".into(),
            modified_cell_bg: "#FFF2CB".into(),
            deleted_row_bg: "#FADEDF".into(),
            inserted_row_bg: "#DCF5E0".into(),
            null_badge_bg: "#EAEDF3".into(),
            success: "#208A3C".into(),
            warning: "#B87400".into(),
            danger: "#DB3B4B".into(),
        }
    }

    pub fn github_light() -> Self {
        Self {
            id: "github-light".into(),
            name: "GitHub Crisp Light".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FFFFFF".into(),
            bg_sidebar: "#F6F8FA".into(),
            bg_surface: "#F6F8FA".into(),
            bg_elevated: "#FFFFFF".into(),
            bg_header: "#EAEFF4".into(),
            bg_row_alt: "#F9FAFB".into(),
            border: "#D0D7DE".into(),
            accent: "#0969DA".into(),
            accent_muted: "#DDF4FF".into(),
            text_primary: "#1F2328".into(),
            text_secondary: "#424A53".into(),
            text_muted: "#6E7781".into(),
            selection_bg: "#D8EAFF".into(),
            selection_border: "#0969DA".into(),
            modified_cell_bg: "#FFF8C5".into(),
            deleted_row_bg: "#FFEBE9".into(),
            inserted_row_bg: "#DAFBE1".into(),
            null_badge_bg: "#EFF1F3".into(),
            success: "#1A7F37".into(),
            warning: "#9A6700".into(),
            danger: "#CF222E".into(),
        }
    }

    pub fn solarized_light() -> Self {
        Self {
            id: "solarized-cream-light".into(),
            name: "Solarized Parchment Light".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FDF6E3".into(),
            bg_sidebar: "#EEE8D5".into(),
            bg_surface: "#F5EFDC".into(),
            bg_elevated: "#FDF8EA".into(),
            bg_header: "#E6DFCB".into(),
            bg_row_alt: "#F7F0DC".into(),
            border: "#D5CCB4".into(),
            accent: "#268BD2".into(),
            accent_muted: "#D9E8F1".into(),
            text_primary: "#073642".into(),
            text_secondary: "#586E75".into(),
            text_muted: "#839496".into(),
            selection_bg: "#D5E6EE".into(),
            selection_border: "#268BD2".into(),
            modified_cell_bg: "#F3E4B5".into(),
            deleted_row_bg: "#F8D7D4".into(),
            inserted_row_bg: "#DDF0CD".into(),
            null_badge_bg: "#E9E2CE".into(),
            success: "#2AA198".into(),
            warning: "#B58900".into(),
            danger: "#DC322F".into(),
        }
    }

    pub fn one_dark_pro() -> Self {
        Self {
            id: "one-dark-pro".into(),
            name: "One Dark Pro".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#282C34".into(),
            bg_sidebar: "#21252B".into(),
            bg_surface: "#2C313C".into(),
            bg_elevated: "#333842".into(),
            bg_header: "#1E2228".into(),
            bg_row_alt: "#2B303B".into(),
            border: "#3B404C".into(),
            accent: "#61AFEF".into(),
            accent_muted: "#263B52".into(),
            text_primary: "#ABB2BF".into(),
            text_secondary: "#8D95A5".into(),
            text_muted: "#5C6370".into(),
            selection_bg: "#2C486B".into(),
            selection_border: "#61AFEF".into(),
            modified_cell_bg: "#423922".into(),
            deleted_row_bg: "#47272C".into(),
            inserted_row_bg: "#243C2E".into(),
            null_badge_bg: "#353B45".into(),
            success: "#98C379".into(),
            warning: "#E5C07B".into(),
            danger: "#E06C75".into(),
        }
    }

    pub fn dracula_vivid() -> Self {
        Self {
            id: "dracula-vivid".into(),
            name: "Dracula Vivid".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#282A36".into(),
            bg_sidebar: "#21222C".into(),
            bg_surface: "#2F3241".into(),
            bg_elevated: "#383B4C".into(),
            bg_header: "#1D1E27".into(),
            bg_row_alt: "#2C2E3B".into(),
            border: "#44475A".into(),
            accent: "#BD93F9".into(),
            accent_muted: "#3D315C".into(),
            text_primary: "#F8F8F2".into(),
            text_secondary: "#CFCFE0".into(),
            text_muted: "#6272A4".into(),
            selection_bg: "#44475A".into(),
            selection_border: "#BD93F9".into(),
            modified_cell_bg: "#4A3A20".into(),
            deleted_row_bg: "#4C2029".into(),
            inserted_row_bg: "#214030".into(),
            null_badge_bg: "#3A3D4D".into(),
            success: "#50FA7B".into(),
            warning: "#FFB86C".into(),
            danger: "#FF5555".into(),
        }
    }

    pub fn high_contrast_amber() -> Self {
        Self {
            id: "high-contrast-amber".into(),
            name: "High Contrast Amber Phosphor".into(),
            author: "Amit Anand".into(),
            is_dark: true,
            bg_base: "#050505".into(),
            bg_sidebar: "#101010".into(),
            bg_surface: "#151515".into(),
            bg_elevated: "#1E1E1E".into(),
            bg_header: "#161612".into(),
            bg_row_alt: "#0C0C0C".into(),
            border: "#A16207".into(),
            accent: "#FACC15".into(),
            accent_muted: "#422006".into(),
            text_primary: "#FEFCE8".into(),
            text_secondary: "#FDE68A".into(),
            text_muted: "#CA8A04".into(),
            selection_bg: "#713F12".into(),
            selection_border: "#FDE047".into(),
            modified_cell_bg: "#422006".into(),
            deleted_row_bg: "#450A0A".into(),
            inserted_row_bg: "#052E16".into(),
            null_badge_bg: "#262626".into(),
            success: "#4ADE80".into(),
            warning: "#FACC15".into(),
            danger: "#F87171".into(),
        }
    }

    pub fn high_contrast_light() -> Self {
        Self {
            id: "high-contrast-light".into(),
            name: "High Contrast Light (Paper)".into(),
            author: "Amit Anand".into(),
            is_dark: false,
            bg_base: "#FFFFFF".into(),
            bg_sidebar: "#EAECEF".into(),
            bg_surface: "#F5F7FA".into(),
            bg_elevated: "#FFFFFF".into(),
            bg_header: "#E2E6EC".into(),
            bg_row_alt: "#F4F6F9".into(),
            border: "#334155".into(),
            accent: "#0044CC".into(),
            accent_muted: "#CBDFFE".into(),
            text_primary: "#000000".into(),
            text_secondary: "#1E293B".into(),
            text_muted: "#475569".into(),
            selection_bg: "#BFDBFE".into(),
            selection_border: "#0044CC".into(),
            modified_cell_bg: "#FEF08A".into(),
            deleted_row_bg: "#FECACA".into(),
            inserted_row_bg: "#BBF7D0".into(),
            null_badge_bg: "#CBD5E1".into(),
            success: "#047857".into(),
            warning: "#B45309".into(),
            danger: "#B91C1C".into(),
        }
    }
}

pub fn parse_hex_color_rgba(hex: &str) -> Option<(u8, u8, u8, u8)> {
    let clean = hex.trim().trim_start_matches('#');
    match clean.len() {
        6 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            Some((r, g, b, 255))
        }
        8 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            let a = u8::from_str_radix(&clean[6..8], 16).ok()?;
            Some((r, g, b, a))
        }
        _ => None,
    }
}
