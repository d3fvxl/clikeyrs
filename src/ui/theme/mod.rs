//! Theme system for the terminal UI
//!
//! Provides a comprehensive theming system with multiple built-in color schemes,
//! typography settings, and extensible theme support. Follows modern design
//! principles with accessibility considerations.

use ratatui::style::{Color, Modifier, Style};

pub mod colors;
pub mod presets;

pub use colors::*;
pub use presets::*;

/// Complete theme definition for the application
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme metadata
    pub metadata: ThemeMetadata,
    /// Color palette
    pub colors: ColorPalette,
    /// Typography and styling
    pub typography: Typography,
    /// Component-specific styles
    pub components: ComponentStyles,
}

/// Theme metadata and information
#[derive(Debug, Clone)]
pub struct ThemeMetadata {
    /// Theme name
    pub name: String,
    /// Theme description
    pub description: String,
    /// Theme author
    pub author: String,
    /// Theme version
    pub version: String,
    /// Whether this is a dark theme
    pub is_dark: bool,
    /// Accessibility features
    pub accessibility: AccessibilityFeatures,
}

/// Typography and text styling configuration
#[derive(Debug, Clone)]
pub struct Typography {
    /// Default text style
    pub default: Style,
    /// Heading styles
    pub headings: HeadingStyles,
    /// Code and monospace styles
    pub code: CodeStyles,
    /// Special text styles
    pub special: SpecialTextStyles,
}

/// Heading style variants
#[derive(Debug, Clone)]
pub struct HeadingStyles {
    /// Main title (H1)
    pub title: Style,
    /// Section header (H2)
    pub section: Style,
    /// Subsection header (H3)
    pub subsection: Style,
}

/// Code and monospace styling
#[derive(Debug, Clone)]
pub struct CodeStyles {
    /// Regular code text
    pub normal: Style,
    /// Correctly typed code
    pub correct: Style,
    /// Incorrectly typed code
    pub error: Style,
    /// Current typing position
    pub cursor: Style,
    /// Untyped code (future)
    pub pending: Style,
}

/// Special text styling for UI elements
#[derive(Debug, Clone)]
pub struct SpecialTextStyles {
    /// Success messages
    pub success: Style,
    /// Error messages
    pub error: Style,
    /// Warning messages
    pub warning: Style,
    /// Info messages
    pub info: Style,
    /// Subtle/secondary text
    pub subtle: Style,
    /// Highlighted text
    pub highlight: Style,
}

/// Component-specific styling
#[derive(Debug, Clone)]
pub struct ComponentStyles {
    /// Progress bar styles
    pub progress_bar: ProgressBarStyles,
    /// Statistics panel styles
    pub stats_panel: StatsPanelStyles,
    /// Border and frame styles
    pub borders: BorderStyles,
    /// Button and interactive element styles
    pub interactive: InteractiveStyles,
}

/// Progress bar styling
#[derive(Debug, Clone)]
pub struct ProgressBarStyles {
    /// Completed portion
    pub filled: Style,
    /// Empty portion
    pub empty: Style,
    /// Progress bar border
    pub border: Style,
}

/// Statistics panel styling
#[derive(Debug, Clone)]
pub struct StatsPanelStyles {
    /// Label text
    pub labels: Style,
    /// Value text
    pub values: Style,
    /// Good performance values
    pub good_values: Style,
    /// Poor performance values
    pub poor_values: Style,
}

/// Border and frame styling
#[derive(Debug, Clone)]
pub struct BorderStyles {
    /// Default border
    pub default: Style,
    /// Focused/active border
    pub focused: Style,
    /// Error state border
    pub error: Style,
    /// Success state border
    pub success: Style,
}

/// Interactive element styling
#[derive(Debug, Clone)]
pub struct InteractiveStyles {
    /// Normal state
    pub normal: Style,
    /// Hover state
    pub hover: Style,
    /// Active/pressed state
    pub active: Style,
    /// Disabled state
    pub disabled: Style,
}

/// Accessibility feature flags
#[derive(Debug, Clone)]
pub struct AccessibilityFeatures {
    /// High contrast mode compatible
    pub high_contrast: bool,
    /// Colorblind friendly
    pub colorblind_friendly: bool,
    /// Reduced motion (no animations)
    pub reduced_motion: bool,
    /// Screen reader friendly
    pub screen_reader_friendly: bool,
}

/// Theme provider trait for components
pub trait ThemeProvider {
    /// Get the current theme
    fn theme(&self) -> &Theme;

    /// Set a new theme
    fn set_theme(&mut self, theme: Theme);

    /// Get theme by name from built-in presets
    fn get_preset_theme(&self, name: &str) -> Option<Theme> {
        match name {
            "dark" => Some(presets::dark_theme()),
            "light" => Some(presets::light_theme()),
            "monokai" => Some(presets::monokai_theme()),
            "solarized_dark" => Some(presets::solarized_dark_theme()),
            "solarized_light" => Some(presets::solarized_light_theme()),
            "high_contrast" => Some(presets::high_contrast_theme()),
            _ => None,
        }
    }

    /// List available preset theme names
    fn preset_theme_names(&self) -> Vec<&'static str> {
        vec![
            "dark",
            "light",
            "monokai",
            "solarized_dark",
            "solarized_light",
            "high_contrast",
        ]
    }
}

/// Style helper functions
impl Theme {
    /// Get style for typing feedback based on correctness
    pub fn typing_style(&self, is_correct: bool, is_current: bool) -> Style {
        if is_current {
            self.typography.code.cursor
        } else if is_correct {
            self.typography.code.correct
        } else {
            self.typography.code.error
        }
    }

    /// Get performance-based style for statistics
    pub fn performance_style(&self, is_good: bool) -> Style {
        if is_good {
            self.components.stats_panel.good_values
        } else {
            self.components.stats_panel.poor_values
        }
    }

    /// Get border style based on state
    pub fn border_style(&self, state: BorderState) -> Style {
        match state {
            BorderState::Normal => self.components.borders.default,
            BorderState::Focused => self.components.borders.focused,
            BorderState::Error => self.components.borders.error,
            BorderState::Success => self.components.borders.success,
        }
    }

    /// Check if theme is suitable for current terminal
    pub fn is_compatible(&self) -> bool {
        // Check if terminal supports the colors used in this theme
        // This is a simplified check - in practice, you might want to
        // detect terminal capabilities more thoroughly
        true
    }
}

/// Border state for styling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderState {
    Normal,
    Focused,
    Error,
    Success,
}

/// Create a style with foreground color
pub fn fg(color: Color) -> Style {
    Style::default().fg(color)
}

/// Create a style with background color
pub fn bg(color: Color) -> Style {
    Style::default().bg(color)
}

/// Create a style with foreground and background colors
pub fn colors(fg_color: Color, bg_color: Color) -> Style {
    Style::default().fg(fg_color).bg(bg_color)
}

/// Create a bold style
pub fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

/// Create an italic style
pub fn italic() -> Style {
    Style::default().add_modifier(Modifier::ITALIC)
}

/// Create an underlined style
pub fn underline() -> Style {
    Style::default().add_modifier(Modifier::UNDERLINED)
}

/// Combine multiple styles
pub fn combine_styles(styles: &[Style]) -> Style {
    styles.iter().fold(Style::default(), |acc, style| {
        let mut combined = acc;
        if let Some(fg) = style.fg {
            combined = combined.fg(fg);
        }
        if let Some(bg) = style.bg {
            combined = combined.bg(bg);
        }
        combined = combined.add_modifier(style.add_modifier);
        combined = combined.remove_modifier(style.sub_modifier);
        combined
    })
}

/// Default theme implementation
impl Default for Theme {
    fn default() -> Self {
        presets::dark_theme()
    }
}

impl Default for AccessibilityFeatures {
    fn default() -> Self {
        Self {
            high_contrast: false,
            colorblind_friendly: false,
            reduced_motion: false,
            screen_reader_friendly: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let theme = Theme::default();
        assert_eq!(theme.metadata.name, "Dark");
        assert!(theme.metadata.is_dark);
    }

    #[test]
    fn test_style_helpers() {
        let style1 = fg(Color::Red);
        let style2 = bg(Color::Blue);
        let combined = combine_styles(&[style1, style2]);

        assert_eq!(combined.fg, Some(Color::Red));
        assert_eq!(combined.bg, Some(Color::Blue));
    }

    #[test]
    fn test_typing_style() {
        let theme = Theme::default();

        let correct_style = theme.typing_style(true, false);
        let error_style = theme.typing_style(false, false);
        let current_style = theme.typing_style(true, true);

        assert_ne!(correct_style, error_style);
        assert_ne!(current_style, correct_style);
    }

    #[test]
    fn test_border_states() {
        let theme = Theme::default();

        let normal = theme.border_style(BorderState::Normal);
        let focused = theme.border_style(BorderState::Focused);
        let error = theme.border_style(BorderState::Error);
        let success = theme.border_style(BorderState::Success);

        // All should be different (in a well-designed theme)
        assert_ne!(normal, focused);
        assert_ne!(normal, error);
        assert_ne!(normal, success);
    }

    struct TestThemeProvider {
        theme: Theme,
    }

    impl ThemeProvider for TestThemeProvider {
        fn theme(&self) -> &Theme {
            &self.theme
        }

        fn set_theme(&mut self, theme: Theme) {
            self.theme = theme;
        }
    }

    #[test]
    fn test_theme_provider() {
        let mut provider = TestThemeProvider {
            theme: Theme::default(),
        };

        assert_eq!(provider.theme().metadata.name, "Dark");

        if let Some(light_theme) = provider.get_preset_theme("light") {
            provider.set_theme(light_theme);
            assert_eq!(provider.theme().metadata.name, "Light");
        }

        let names = provider.preset_theme_names();
        assert!(names.contains(&"dark"));
        assert!(names.contains(&"light"));
        assert!(names.len() >= 2);
    }
}
