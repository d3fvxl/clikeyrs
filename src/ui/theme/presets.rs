//! Essential theme presets
//!
//! Provides essential pre-built themes focusing on dark, light, and
//! high contrast variants for optimal readability and accessibility.

use super::{colors::colors, *};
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
                    .bg(colors::CYAN_400)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED),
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
                filled: Style::default()
                    .fg(colors::CYAN_400)
                    .add_modifier(Modifier::BOLD),
                empty: Style::default().fg(colors::GRAY_800),
                border: Style::default().fg(colors::GRAY_600),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(colors::GRAY_300),
                values: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
                good_values: Style::default()
                    .fg(colors::GREEN_400)
                    .add_modifier(Modifier::BOLD),
                poor_values: Style::default()
                    .fg(colors::RED_400)
                    .add_modifier(Modifier::BOLD),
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
                active: Style::default()
                    .fg(colors::BLUE_400)
                    .add_modifier(Modifier::BOLD),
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
                    .bg(colors::BLUE_700)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED),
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
                filled: Style::default()
                    .fg(colors::BLUE_600)
                    .add_modifier(Modifier::BOLD),
                empty: Style::default().fg(colors::GRAY_200),
                border: Style::default().fg(colors::GRAY_400),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default().fg(colors::GRAY_600),
                values: Style::default()
                    .fg(colors::GRAY_900)
                    .add_modifier(Modifier::BOLD),
                good_values: Style::default()
                    .fg(colors::GREEN_700)
                    .add_modifier(Modifier::BOLD),
                poor_values: Style::default()
                    .fg(colors::RED_700)
                    .add_modifier(Modifier::BOLD),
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
                active: Style::default()
                    .fg(colors::BLUE_700)
                    .add_modifier(Modifier::BOLD),
                disabled: Style::default().fg(colors::GRAY_400),
            },
        },
    }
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
            default: Style::default()
                .fg(colors::WHITE)
                .add_modifier(Modifier::BOLD),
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
                normal: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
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
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED),
                pending: Style::default()
                    .fg(colors::GRAY_400)
                    .add_modifier(Modifier::BOLD),
            },
            special: SpecialTextStyles {
                success: Style::default()
                    .fg(colors::GREEN_300)
                    .add_modifier(Modifier::BOLD),
                error: Style::default()
                    .fg(colors::RED_300)
                    .add_modifier(Modifier::BOLD),
                warning: Style::default()
                    .fg(colors::YELLOW_300)
                    .add_modifier(Modifier::BOLD),
                info: Style::default()
                    .fg(colors::BLUE_300)
                    .add_modifier(Modifier::BOLD),
                subtle: Style::default().fg(colors::GRAY_400),
                highlight: Style::default()
                    .fg(colors::YELLOW_200)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            },
        },
        components: ComponentStyles {
            progress_bar: ProgressBarStyles {
                filled: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
                empty: Style::default().fg(colors::GRAY_700),
                border: Style::default().fg(colors::WHITE),
            },
            stats_panel: StatsPanelStyles {
                labels: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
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
                normal: Style::default()
                    .fg(colors::WHITE)
                    .add_modifier(Modifier::BOLD),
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
        ("high_contrast", high_contrast_theme()),
    ]
}

/// Get preset theme names
pub fn preset_names() -> Vec<&'static str> {
    vec!["dark", "light", "high_contrast"]
}

/// Get a preset theme by name
pub fn get_preset(name: &str) -> Option<Theme> {
    match name {
        "dark" => Some(dark_theme()),
        "light" => Some(light_theme()),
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
        assert_eq!(presets.len(), 3);

        let names: Vec<&str> = presets.iter().map(|(name, _)| *name).collect();
        assert!(names.contains(&"dark"));
        assert!(names.contains(&"light"));
        assert!(names.contains(&"high_contrast"));
    }

    #[test]
    fn test_preset_retrieval() {
        assert!(get_preset("dark").is_some());
        assert!(get_preset("light").is_some());
        assert!(get_preset("high_contrast").is_some());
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
}
