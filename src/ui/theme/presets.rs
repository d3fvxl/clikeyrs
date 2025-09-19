//! Theme presets with popular color schemes
//!
//! Provides pre-built themes including popular schemes like Monokai, Solarized,
//! and accessibility-focused themes. Each theme is carefully crafted for optimal
//! readability and user experience in terminal environments.

use super::{
    colors::{colors, terminal_colors},
    *,
};
use ratatui::style::{Color, Modifier, Style};

/// Create the default dark theme
pub fn dark_theme() -> Theme {
    Theme {
        metadata: ThemeMetadata {
            name: "Dark".to_string(),
            description: "Modern dark theme with blue accents".to_string(),
            author: "Clikeyrs Team".to_string(),
            version: "1.0.0".to_string(),
            is_dark: true,
            accessibility: AccessibilityFeatures::default(),
        },
        colors: ColorPalette::default(),
        typography: Typography {
            default: Style::default().fg(colors::WHITE),
            headings: HeadingStyles {
                title: Style::default()
                    .fg(colors::CYAN_400)
                    .add_modifier(Modifier::BOLD),
                section: Style::default()
                    .fg(colors::BLUE_400)
                    .add_modifier(Modifier::BOLD),
                subsection: Style::default()
                    .fg(colors::BLUE_300)
                    .add_modifier(Modifier::UNDERLINED),
            },
            code: CodeStyles {
                normal: Style::default().fg(colors::WHITE),
                correct: Style::default().fg(colors::GREEN_400),
                error: Style::default().fg(colors::RED_400).bg(colors::RED_900),
                cursor: Style::default()
                    .fg(colors::BLACK)
                    .bg(colors::YELLOW_400)
                    .add_modifier(Modifier::BOLD),
                pending: Style::default().fg(colors::GRAY_500),
            },
            special: SpecialTextStyles {
                success: Style::default().fg(colors::GREEN_400),
                error: Style::default().fg(colors::RED_400),
                warning: Style::default().fg(colors::YELLOW_400),
                info: Style::default().fg(colors::BLUE_400),
                subtle: Style::default().fg(colors::GRAY_500),
                highlight: Style::default()
                    .fg(colors::YELLOW_300)
                    .add_modifier(Modifier::BOLD),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default().fg(colors::GREEN_500),
                empty: Style::default().fg(colors::GRAY_700),
                border: Style::default().fg(colors::GRAY_600),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(colors::GRAY_300),
                values: Style::default().fg(colors::WHITE).add_modifier(Modifier::BOLD),
                good_values: Style::default().fg(colors::GREEN_400).add_modifier(Modifier::BOLD),
                poor_values: Style::default().fg(colors::RED_400).add_modifier(Modifier::BOLD),
            },
            borders: BorderStyles {
                default: Style::default().fg(colors::GRAY_600),
                focused: Style::default().fg(colors::BLUE_500),
                error: Style::default().fg(colors::RED_500),
                success: Style::default().fg(colors::GREEN_500),
            },
            interactive: InteractiveStyles {
                normal: Style::default().fg(colors::WHITE),
                hover: Style::default().fg(colors::BLUE_300),
                active: Style::default().fg(colors::BLUE_400).add_modifier(Modifier::BOLD),
                disabled: Style::default().fg(colors::GRAY_600),
            },
        },
    }
}

/// Create a clean light theme
pub fn light_theme() -> Theme {
    Theme {
        metadata: ThemeMetadata {
            name: "Light".to_string(),
            description: "Clean light theme with blue accents".to_string(),
            author: "Clikeyrs Team".to_string(),
            version: "1.0.0".to_string(),
            is_dark: false,
            accessibility: AccessibilityFeatures::default(),
        },
        colors: ColorPalette {
            primary: PrimaryColors {
                brand: colors::BLUE_600,
                brand_secondary: colors::CYAN_600,
                brand_light: colors::BLUE_400,
                brand_dark: colors::BLUE_800,
            },
            semantic: SemanticColors {
                success: colors::GREEN_600,
                success_light: colors::GREEN_500,
                error: colors::RED_600,
                error_light: colors::RED_500,
                warning: colors::YELLOW_600,
                warning_light: colors::YELLOW_500,
                info: colors::BLUE_600,
                info_light: colors::BLUE_500,
            },
            backgrounds: BackgroundColors {
                primary: colors::WHITE,
                secondary: colors::GRAY_100,
                tertiary: colors::GRAY_200,
                overlay: Color::Rgb(255, 255, 255),
                active: colors::BLUE_100,
                hover: colors::GRAY_50,
            },
            text: TextColors {
                primary: colors::GRAY_900,
                secondary: colors::GRAY_700,
                tertiary: colors::GRAY_500,
                inverted: colors::WHITE,
                muted: colors::GRAY_400,
            },
            syntax: SyntaxColors {
                keyword: colors::PURPLE_600,
                string: colors::GREEN_600,
                number: colors::CYAN_600,
                comment: colors::GRAY_500,
                function: colors::BLUE_600,
                variable: colors::GRAY_900,
                type_name: colors::YELLOW_700,
                operator: colors::CYAN_700,
                punctuation: colors::GRAY_600,
            },
            accents: AccentColors {
                progress: colors::GREEN_600,
                cursor: colors::BLUE_600,
                selection: colors::BLUE_200,
                border_normal: colors::GRAY_300,
                border_focus: colors::BLUE_500,
                border_error: colors::RED_500,
                chart_primary: colors::BLUE_600,
                chart_secondary: colors::CYAN_600,
            },
        },
        typography: Typography {
            default: Style::default().fg(colors::GRAY_900),
            headings: HeadingStyles {
                title: Style::default()
                    .fg(colors::BLUE_700)
                    .add_modifier(Modifier::BOLD),
                section: Style::default()
                    .fg(colors::BLUE_600)
                    .add_modifier(Modifier::BOLD),
                subsection: Style::default()
                    .fg(colors::BLUE_500)
                    .add_modifier(Modifier::UNDERLINED),
            },
            code: CodeStyles {
                normal: Style::default().fg(colors::GRAY_900),
                correct: Style::default().fg(colors::GREEN_700),
                error: Style::default().fg(colors::RED_700).bg(colors::RED_100),
                cursor: Style::default()
                    .fg(colors::WHITE)
                    .bg(colors::BLUE_600)
                    .add_modifier(Modifier::BOLD),
                pending: Style::default().fg(colors::GRAY_400),
            },
            special: SpecialTextStyles {
                success: Style::default().fg(colors::GREEN_600),
                error: Style::default().fg(colors::RED_600),
                warning: Style::default().fg(colors::YELLOW_600),
                info: Style::default().fg(colors::BLUE_600),
                subtle: Style::default().fg(colors::GRAY_500),
                highlight: Style::default()
                    .fg(colors::BLUE_700)
                    .add_modifier(Modifier::BOLD),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default().fg(colors::GREEN_600),
                empty: Style::default().fg(colors::GRAY_300),
                border: Style::default().fg(colors::GRAY_400),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(colors::GRAY_600),
                values: Style::default().fg(colors::GRAY_900).add_modifier(Modifier::BOLD),
                good_values: Style::default().fg(colors::GREEN_700).add_modifier(Modifier::BOLD),
                poor_values: Style::default().fg(colors::RED_700).add_modifier(Modifier::BOLD),
            },
            borders: BorderStyles {
                default: Style::default().fg(colors::GRAY_300),
                focused: Style::default().fg(colors::BLUE_500),
                error: Style::default().fg(colors::RED_500),
                success: Style::default().fg(colors::GREEN_500),
            },
            interactive: InteractiveStyles {
                normal: Style::default().fg(colors::GRAY_900),
                hover: Style::default().fg(colors::BLUE_600),
                active: Style::default().fg(colors::BLUE_700).add_modifier(Modifier::BOLD),
                disabled: Style::default().fg(colors::GRAY_400),
            },
        },
    }
}

/// Create Monokai theme (popular dark theme)
pub fn monokai_theme() -> Theme {
    // Monokai colors
    let bg = Color::Rgb(39, 40, 34);
    let fg = Color::Rgb(248, 248, 242);
    let comment = Color::Rgb(117, 113, 94);
    let red = Color::Rgb(249, 38, 114);
    let orange = Color::Rgb(253, 151, 31);
    let yellow = Color::Rgb(230, 219, 116);
    let green = Color::Rgb(166, 226, 46);
    let blue = Color::Rgb(102, 217, 239);
    let purple = Color::Rgb(174, 129, 255);

    Theme {
        metadata: ThemeMetadata {
            name: "Monokai".to_string(),
            description: "Popular dark theme from Sublime Text".to_string(),
            author: "Monokai".to_string(),
            version: "1.0.0".to_string(),
            is_dark: true,
            accessibility: AccessibilityFeatures::default(),
        },
        colors: ColorPalette {
            primary: PrimaryColors {
                brand: purple,
                brand_secondary: blue,
                brand_light: Color::Rgb(200, 150, 255),
                brand_dark: Color::Rgb(150, 100, 220),
            },
            semantic: SemanticColors {
                success: green,
                success_light: Color::Rgb(200, 240, 100),
                error: red,
                error_light: Color::Rgb(255, 100, 150),
                warning: orange,
                warning_light: yellow,
                info: blue,
                info_light: Color::Rgb(150, 230, 255),
            },
            backgrounds: BackgroundColors {
                primary: bg,
                secondary: Color::Rgb(49, 50, 44),
                tertiary: Color::Rgb(59, 60, 54),
                overlay: Color::Rgb(20, 20, 20),
                active: Color::Rgb(69, 70, 64),
                hover: Color::Rgb(54, 55, 49),
            },
            text: TextColors {
                primary: fg,
                secondary: Color::Rgb(200, 200, 190),
                tertiary: comment,
                inverted: Color::Rgb(39, 40, 34),
                muted: Color::Rgb(150, 150, 140),
            },
            syntax: SyntaxColors {
                keyword: red,
                string: yellow,
                number: purple,
                comment,
                function: green,
                variable: fg,
                type_name: blue,
                operator: red,
                punctuation: fg,
            },
            accents: AccentColors {
                progress: green,
                cursor: orange,
                selection: Color::Rgb(69, 70, 64),
                border_normal: Color::Rgb(69, 70, 64),
                border_focus: purple,
                border_error: red,
                chart_primary: purple,
                chart_secondary: blue,
            },
        },
        typography: Typography {
            default: Style::default().fg(fg),
            headings: HeadingStyles {
                title: Style::default().fg(purple).add_modifier(Modifier::BOLD),
                section: Style::default().fg(blue).add_modifier(Modifier::BOLD),
                subsection: Style::default().fg(green).add_modifier(Modifier::UNDERLINED),
            },
            code: CodeStyles {
                normal: Style::default().fg(fg),
                correct: Style::default().fg(green),
                error: Style::default().fg(red).bg(Color::Rgb(60, 30, 30)),
                cursor: Style::default()
                    .fg(bg)
                    .bg(orange)
                    .add_modifier(Modifier::BOLD),
                pending: Style::default().fg(comment),
            },
            special: SpecialTextStyles {
                success: Style::default().fg(green),
                error: Style::default().fg(red),
                warning: Style::default().fg(orange),
                info: Style::default().fg(blue),
                subtle: Style::default().fg(comment),
                highlight: Style::default().fg(yellow).add_modifier(Modifier::BOLD),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default().fg(green),
                empty: Style::default().fg(comment),
                border: Style::default().fg(Color::Rgb(69, 70, 64)),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(Color::Rgb(200, 200, 190)),
                values: Style::default().fg(fg).add_modifier(Modifier::BOLD),
                good_values: Style::default().fg(green).add_modifier(Modifier::BOLD),
                poor_values: Style::default().fg(red).add_modifier(Modifier::BOLD),
            },
            borders: BorderStyles {
                default: Style::default().fg(Color::Rgb(69, 70, 64)),
                focused: Style::default().fg(purple),
                error: Style::default().fg(red),
                success: Style::default().fg(green),
            },
            interactive: InteractiveStyles {
                normal: Style::default().fg(fg),
                hover: Style::default().fg(blue),
                active: Style::default().fg(purple).add_modifier(Modifier::BOLD),
                disabled: Style::default().fg(comment),
            },
        },
    }
}

/// Create Solarized Dark theme
pub fn solarized_dark_theme() -> Theme {
    // Solarized colors
    let base03 = Color::Rgb(0, 43, 54);
    let base02 = Color::Rgb(7, 54, 66);
    let base01 = Color::Rgb(88, 110, 117);
    let base00 = Color::Rgb(101, 123, 131);
    let base0 = Color::Rgb(131, 148, 150);
    let base1 = Color::Rgb(147, 161, 161);
    let base2 = Color::Rgb(238, 232, 213);
    let base3 = Color::Rgb(253, 246, 227);
    let yellow = Color::Rgb(181, 137, 0);
    let orange = Color::Rgb(203, 75, 22);
    let red = Color::Rgb(220, 50, 47);
    let magenta = Color::Rgb(211, 54, 130);
    let violet = Color::Rgb(108, 113, 196);
    let blue = Color::Rgb(38, 139, 210);
    let cyan = Color::Rgb(42, 161, 152);
    let green = Color::Rgb(133, 153, 0);

    Theme {
        metadata: ThemeMetadata {
            name: "Solarized Dark".to_string(),
            description: "Popular Solarized dark color scheme".to_string(),
            author: "Ethan Schoonover".to_string(),
            version: "1.0.0".to_string(),
            is_dark: true,
            accessibility: AccessibilityFeatures {
                colorblind_friendly: true,
                ..Default::default()
            },
        },
        colors: ColorPalette {
            primary: PrimaryColors {
                brand: blue,
                brand_secondary: cyan,
                brand_light: Color::Rgb(100, 180, 255),
                brand_dark: Color::Rgb(20, 100, 180),
            },
            semantic: SemanticColors {
                success: green,
                success_light: Color::Rgb(160, 180, 50),
                error: red,
                error_light: Color::Rgb(240, 100, 100),
                warning: orange,
                warning_light: yellow,
                info: blue,
                info_light: cyan,
            },
            backgrounds: BackgroundColors {
                primary: base03,
                secondary: base02,
                tertiary: Color::Rgb(20, 60, 75),
                overlay: Color::Rgb(0, 30, 40),
                active: Color::Rgb(30, 70, 85),
                hover: Color::Rgb(15, 50, 65),
            },
            text: TextColors {
                primary: base0,
                secondary: base00,
                tertiary: base01,
                inverted: base03,
                muted: base01,
            },
            syntax: SyntaxColors {
                keyword: green,
                string: cyan,
                number: red,
                comment: base01,
                function: blue,
                variable: base0,
                type_name: yellow,
                operator: green,
                punctuation: base0,
            },
            accents: AccentColors {
                progress: green,
                cursor: orange,
                selection: base02,
                border_normal: base01,
                border_focus: blue,
                border_error: red,
                chart_primary: blue,
                chart_secondary: cyan,
            },
        },
        typography: Typography {
            default: Style::default().fg(base0),
            headings: HeadingStyles {
                title: Style::default().fg(blue).add_modifier(Modifier::BOLD),
                section: Style::default().fg(cyan).add_modifier(Modifier::BOLD),
                subsection: Style::default().fg(green).add_modifier(Modifier::UNDERLINED),
            },
            code: CodeStyles {
                normal: Style::default().fg(base0),
                correct: Style::default().fg(green),
                error: Style::default().fg(red).bg(Color::Rgb(50, 20, 20)),
                cursor: Style::default()
                    .fg(base03)
                    .bg(orange)
                    .add_modifier(Modifier::BOLD),
                pending: Style::default().fg(base01),
            },
            special: SpecialTextStyles {
                success: Style::default().fg(green),
                error: Style::default().fg(red),
                warning: Style::default().fg(orange),
                info: Style::default().fg(blue),
                subtle: Style::default().fg(base01),
                highlight: Style::default().fg(yellow).add_modifier(Modifier::BOLD),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default().fg(green),
                empty: Style::default().fg(base01),
                border: Style::default().fg(base01),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(base00),
                values: Style::default().fg(base0).add_modifier(Modifier::BOLD),
                good_values: Style::default().fg(green).add_modifier(Modifier::BOLD),
                poor_values: Style::default().fg(red).add_modifier(Modifier::BOLD),
            },
            borders: BorderStyles {
                default: Style::default().fg(base01),
                focused: Style::default().fg(blue),
                error: Style::default().fg(red),
                success: Style::default().fg(green),
            },
            interactive: InteractiveStyles {
                normal: Style::default().fg(base0),
                hover: Style::default().fg(cyan),
                active: Style::default().fg(blue).add_modifier(Modifier::BOLD),
                disabled: Style::default().fg(base01),
            },
        },
    }
}

/// Create Solarized Light theme
pub fn solarized_light_theme() -> Theme {
    let mut theme = solarized_dark_theme();

    // Swap the background colors for light theme
    theme.metadata.name = "Solarized Light".to_string();
    theme.metadata.description = "Popular Solarized light color scheme".to_string();
    theme.metadata.is_dark = false;

    let base03 = Color::Rgb(0, 43, 54);
    let base02 = Color::Rgb(7, 54, 66);
    let base01 = Color::Rgb(88, 110, 117);
    let base00 = Color::Rgb(101, 123, 131);
    let base0 = Color::Rgb(131, 148, 150);
    let base1 = Color::Rgb(147, 161, 161);
    let base2 = Color::Rgb(238, 232, 213);
    let base3 = Color::Rgb(253, 246, 227);

    // Invert background and text colors
    theme.colors.backgrounds.primary = base3;
    theme.colors.backgrounds.secondary = base2;
    theme.colors.backgrounds.tertiary = Color::Rgb(230, 220, 200);
    theme.colors.backgrounds.overlay = Color::Rgb(240, 240, 240);
    theme.colors.backgrounds.active = Color::Rgb(220, 210, 190);
    theme.colors.backgrounds.hover = Color::Rgb(245, 240, 220);

    theme.colors.text.primary = base00;
    theme.colors.text.secondary = base01;
    theme.colors.text.tertiary = base1;
    theme.colors.text.inverted = base3;
    theme.colors.text.muted = base1;

    // Update typography
    theme.typography.default = Style::default().fg(base00);
    theme.typography.code.normal = Style::default().fg(base00);
    theme.typography.code.error = theme.typography.code.error.bg(Color::Rgb(255, 240, 240));
    theme.typography.code.pending = Style::default().fg(base1);

    theme
}

/// Create high contrast theme for accessibility
pub fn high_contrast_theme() -> Theme {
    Theme {
        metadata: ThemeMetadata {
            name: "High Contrast".to_string(),
            description: "High contrast theme for accessibility".to_string(),
            author: "Clikeyrs Team".to_string(),
            version: "1.0.0".to_string(),
            is_dark: true,
            accessibility: AccessibilityFeatures {
                high_contrast: true,
                colorblind_friendly: true,
                screen_reader_friendly: true,
                ..Default::default()
            },
        },
        colors: ColorPalette::default().high_contrast(),
        typography: Typography {
            default: Style::default().fg(colors::WHITE).add_modifier(Modifier::BOLD),
            headings: HeadingStyles {
                title: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                section: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
                subsection: Style::default()
                    .fg(colors::GRAY_300)
                    .add_modifier(Modifier::BOLD),
            },
            code: CodeStyles {
                normal: Style::default().fg(colors::WHITE).add_modifier(Modifier::BOLD),
                correct: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD),
                error: Style::default()
                    .fg(colors::WHITE)
                    .bg(colors::RED_600)
                    .add_modifier(Modifier::BOLD),
                cursor: Style::default()
                    .fg(colors::BLACK)
                    .bg(colors::YELLOW_300)
                    .add_modifier(Modifier::BOLD),
                pending: Style::default().fg(colors::GRAY_400).add_modifier(Modifier::BOLD),
            },
            special: SpecialTextStyles {
                success: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD),
                error: Style::default().fg(colors::RED_300).add_modifier(Modifier::BOLD),
                warning: Style::default()
                    .fg(colors::YELLOW_300)
                    .add_modifier(Modifier::BOLD),
                info: Style::default().fg(colors::BLUE_300).add_modifier(Modifier::BOLD),
                subtle: Style::default().fg(colors::GRAY_400),
                highlight: Style::default()
                    .fg(colors::YELLOW_200)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD),
                empty: Style::default().fg(colors::GRAY_600),
                border: Style::default().fg(colors::WHITE),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(colors::WHITE).add_modifier(Modifier::BOLD),
                values: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                good_values: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                poor_values: Style::default()
                    .fg(colors::RED_300)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            },
            borders: BorderStyles {
                default: Style::default().fg(colors::WHITE),
                focused: Style::default()
                    .fg(colors::BLUE_300)
                    .add_modifier(Modifier::BOLD),
                error: Style::default()
                    .fg(colors::RED_300)
                    .add_modifier(Modifier::BOLD),
                success: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD),
            },
            interactive: InteractiveStyles {
                normal: Style::default().fg(colors::WHITE).add_modifier(Modifier::BOLD),
                hover: Style::default()
                    .fg(colors::BLUE_200)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                active: Style::default()
                    .fg(colors::BLUE_300)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                disabled: Style::default().fg(colors::GRAY_600),
            },
        },
    }
}

/// Get all available theme presets
pub fn all_presets() -> Vec<(&'static str, Theme)> {
    vec![
        ("dark", dark_theme()),
        ("light", light_theme()),
        ("monokai", monokai_theme()),
        ("solarized_dark", solarized_dark_theme()),
        ("solarized_light", solarized_light_theme()),
        ("high_contrast", high_contrast_theme()),
    ]
}

/// Get preset theme names
pub fn preset_names() -> Vec<&'static str> {
    vec![
        "dark",
        "light",
        "monokai",
        "solarized_dark",
        "solarized_light",
        "high_contrast",
    ]
}

/// Get a preset theme by name
pub fn get_preset(name: &str) -> Option<Theme> {
    match name {
        "dark" => Some(dark_theme()),
        "light" => Some(light_theme()),
        "monokai" => Some(monokai_theme()),
        "solarized_dark" => Some(solarized_dark_theme()),
        "solarized_light" => Some(solarized_light_theme()),
        "high_contrast" => Some(high_contrast_theme()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_presets_exist() {
        let presets = all_presets();
        assert_eq!(presets.len(), 6);

        let names: Vec<&str> = presets.iter().map(|(name, _)| *name).collect();
        assert!(names.contains(&"dark"));
        assert!(names.contains(&"light"));
        assert!(names.contains(&"monokai"));
        assert!(names.contains(&"solarized_dark"));
        assert!(names.contains(&"solarized_light"));
        assert!(names.contains(&"high_contrast"));
    }

    #[test]
    fn test_preset_retrieval() {
        assert!(get_preset("dark").is_some());
        assert!(get_preset("light").is_some());
        assert!(get_preset("monokai").is_some());
        assert!(get_preset("nonexistent").is_none());
    }

    #[test]
    fn test_theme_metadata() {
        let dark = dark_theme();
        assert_eq!(dark.metadata.name, "Dark");
        assert!(dark.metadata.is_dark);

        let light = light_theme();
        assert_eq!(light.metadata.name, "Light");
        assert!(!light.metadata.is_dark);

        let high_contrast = high_contrast_theme();
        assert!(high_contrast.metadata.accessibility.high_contrast);
        assert!(high_contrast.metadata.accessibility.colorblind_friendly);
    }

    #[test]
    fn test_solarized_themes() {
        let dark = solarized_dark_theme();
        let light = solarized_light_theme();

        assert!(dark.metadata.is_dark);
        assert!(!light.metadata.is_dark);
        assert_eq!(dark.metadata.author, "Ethan Schoonover");
        assert_eq!(light.metadata.author, "Ethan Schoonover");

        // Both should be colorblind friendly
        assert!(dark.metadata.accessibility.colorblind_friendly);
        assert!(light.metadata.accessibility.colorblind_friendly);
    }
}
