//! Color palette definitions for themes
//!
//! Provides semantic color names and palette structures for consistent
//! color usage across the application. Includes both RGB and indexed colors
//! for maximum terminal compatibility.

use ratatui::style::Color;

/// Complete color palette for a theme
#[derive(Debug, Clone)]
pub struct ColorPalette {
    /// Primary brand colors
    pub primary: PrimaryColors,
    /// Semantic colors for different states
    pub semantic: SemanticColors,
    /// Background colors for different surfaces
    pub backgrounds: BackgroundColors,
    /// Text colors for different contexts
    pub text: TextColors,
    /// Syntax highlighting colors
    pub syntax: SyntaxColors,
    /// UI accent colors
    pub accents: AccentColors,
}

/// Primary brand colors
#[derive(Debug, Clone)]
pub struct PrimaryColors {
    /// Main brand color
    pub brand: Color,
    /// Secondary brand color
    pub brand_secondary: Color,
    /// Brand color variants
    pub brand_light: Color,
    pub brand_dark: Color,
}

/// Semantic colors for different states and meanings
#[derive(Debug, Clone)]
pub struct SemanticColors {
    /// Success states (correct typing, completion)
    pub success: Color,
    /// Success variant for highlights
    pub success_light: Color,
    /// Error states (wrong typing, failures)
    pub error: Color,
    /// Error variant for highlights
    pub error_light: Color,
    /// Warning states (low performance, issues)
    pub warning: Color,
    /// Warning variant for highlights
    pub warning_light: Color,
    /// Information states (tips, neutral info)
    pub info: Color,
    /// Information variant for highlights
    pub info_light: Color,
}

/// Background colors for different UI surfaces
#[derive(Debug, Clone)]
pub struct BackgroundColors {
    /// Main application background
    pub primary: Color,
    /// Secondary surface background (panels, cards)
    pub secondary: Color,
    /// Tertiary surface background (nested elements)
    pub tertiary: Color,
    /// Modal/overlay background
    pub overlay: Color,
    /// Active/selected element background
    pub active: Color,
    /// Hover state background
    pub hover: Color,
}

/// Text colors for different content types
#[derive(Debug, Clone)]
pub struct TextColors {
    /// Primary text color (main content)
    pub primary: Color,
    /// Secondary text color (less important content)
    pub secondary: Color,
    /// Tertiary text color (subtle/disabled content)
    pub tertiary: Color,
    /// Inverted text color (on dark backgrounds)
    pub inverted: Color,
    /// Muted text color (placeholders, hints)
    pub muted: Color,
}

/// Syntax highlighting colors for code content
#[derive(Debug, Clone)]
pub struct SyntaxColors {
    /// Keywords (if, let, fn, etc.)
    pub keyword: Color,
    /// String literals
    pub string: Color,
    /// Numeric literals
    pub number: Color,
    /// Comments
    pub comment: Color,
    /// Function names
    pub function: Color,
    /// Variable names
    pub variable: Color,
    /// Type names
    pub type_name: Color,
    /// Operators (+, -, =, etc.)
    pub operator: Color,
    /// Punctuation (brackets, semicolons, etc.)
    pub punctuation: Color,
}

/// UI accent colors for visual elements
#[derive(Debug, Clone)]
pub struct AccentColors {
    /// Progress indicator color
    pub progress: Color,
    /// Cursor/current position color
    pub cursor: Color,
    /// Selection highlight color
    pub selection: Color,
    /// Border colors for different states
    pub border_normal: Color,
    pub border_focus: Color,
    pub border_error: Color,
    /// Chart and graph colors
    pub chart_primary: Color,
    pub chart_secondary: Color,
}

/// Predefined color constants for easy reference
#[allow(clippy::module_inception)]
pub mod colors {
    use super::Color;

    // Grayscale
    pub const BLACK: Color = Color::Rgb(0, 0, 0);
    pub const WHITE: Color = Color::Rgb(255, 255, 255);
    pub const GRAY_50: Color = Color::Rgb(249, 250, 251);
    pub const GRAY_100: Color = Color::Rgb(243, 244, 246);
    pub const GRAY_200: Color = Color::Rgb(229, 231, 235);
    pub const GRAY_300: Color = Color::Rgb(209, 213, 219);
    pub const GRAY_400: Color = Color::Rgb(156, 163, 175);
    pub const GRAY_500: Color = Color::Rgb(107, 114, 128);
    pub const GRAY_600: Color = Color::Rgb(75, 85, 99);
    pub const GRAY_700: Color = Color::Rgb(55, 65, 81);
    pub const GRAY_800: Color = Color::Rgb(31, 41, 55);
    pub const GRAY_900: Color = Color::Rgb(17, 24, 39);

    // Blues
    pub const BLUE_100: Color = Color::Rgb(219, 234, 254);
    pub const BLUE_200: Color = Color::Rgb(191, 219, 254);
    pub const BLUE_300: Color = Color::Rgb(147, 197, 253);
    pub const BLUE_400: Color = Color::Rgb(96, 165, 250);
    pub const BLUE_500: Color = Color::Rgb(59, 130, 246);
    pub const BLUE_600: Color = Color::Rgb(37, 99, 235);
    pub const BLUE_700: Color = Color::Rgb(29, 78, 216);
    pub const BLUE_800: Color = Color::Rgb(30, 64, 175);
    pub const BLUE_900: Color = Color::Rgb(30, 58, 138);

    // Greens
    pub const GREEN_100: Color = Color::Rgb(220, 252, 231);
    pub const GREEN_200: Color = Color::Rgb(187, 247, 208);
    pub const GREEN_300: Color = Color::Rgb(134, 239, 172);
    pub const GREEN_400: Color = Color::Rgb(74, 222, 128);
    pub const GREEN_500: Color = Color::Rgb(34, 197, 94);
    pub const GREEN_600: Color = Color::Rgb(22, 163, 74);
    pub const GREEN_700: Color = Color::Rgb(21, 128, 61);
    pub const GREEN_800: Color = Color::Rgb(22, 101, 52);
    pub const GREEN_900: Color = Color::Rgb(20, 83, 45);

    // Reds
    pub const RED_100: Color = Color::Rgb(254, 226, 226);
    pub const RED_200: Color = Color::Rgb(254, 202, 202);
    pub const RED_300: Color = Color::Rgb(252, 165, 165);
    pub const RED_400: Color = Color::Rgb(248, 113, 113);
    pub const RED_500: Color = Color::Rgb(239, 68, 68);
    pub const RED_600: Color = Color::Rgb(220, 38, 38);
    pub const RED_700: Color = Color::Rgb(185, 28, 28);
    pub const RED_800: Color = Color::Rgb(153, 27, 27);
    pub const RED_900: Color = Color::Rgb(127, 29, 29);

    // Yellows/Oranges
    pub const YELLOW_100: Color = Color::Rgb(254, 249, 195);
    pub const YELLOW_200: Color = Color::Rgb(254, 240, 138);
    pub const YELLOW_300: Color = Color::Rgb(253, 224, 71);
    pub const YELLOW_400: Color = Color::Rgb(250, 204, 21);
    pub const YELLOW_500: Color = Color::Rgb(234, 179, 8);
    pub const YELLOW_600: Color = Color::Rgb(202, 138, 4);
    pub const YELLOW_700: Color = Color::Rgb(161, 98, 7);
    pub const YELLOW_800: Color = Color::Rgb(133, 77, 14);
    pub const YELLOW_900: Color = Color::Rgb(113, 63, 18);

    // Purples
    pub const PURPLE_100: Color = Color::Rgb(243, 232, 255);
    pub const PURPLE_200: Color = Color::Rgb(233, 213, 255);
    pub const PURPLE_300: Color = Color::Rgb(216, 180, 254);
    pub const PURPLE_400: Color = Color::Rgb(196, 144, 254);
    pub const PURPLE_500: Color = Color::Rgb(168, 85, 247);
    pub const PURPLE_600: Color = Color::Rgb(147, 51, 234);
    pub const PURPLE_700: Color = Color::Rgb(126, 34, 206);
    pub const PURPLE_800: Color = Color::Rgb(107, 33, 168);
    pub const PURPLE_900: Color = Color::Rgb(88, 28, 135);

    // Cyans/Teals
    pub const CYAN_100: Color = Color::Rgb(207, 250, 254);
    pub const CYAN_200: Color = Color::Rgb(165, 243, 252);
    pub const CYAN_300: Color = Color::Rgb(103, 232, 249);
    pub const CYAN_400: Color = Color::Rgb(34, 211, 238);
    pub const CYAN_500: Color = Color::Rgb(6, 182, 212);
    pub const CYAN_600: Color = Color::Rgb(8, 145, 178);
    pub const CYAN_700: Color = Color::Rgb(14, 116, 144);
    pub const CYAN_800: Color = Color::Rgb(21, 94, 117);
    pub const CYAN_900: Color = Color::Rgb(22, 78, 99);
}

/// Terminal-safe color constants (for older terminals)
pub mod terminal_colors {
    use super::Color;

    // Basic ANSI colors
    pub const BLACK: Color = Color::Black;
    pub const RED: Color = Color::Red;
    pub const GREEN: Color = Color::Green;
    pub const YELLOW: Color = Color::Yellow;
    pub const BLUE: Color = Color::Blue;
    pub const MAGENTA: Color = Color::Magenta;
    pub const CYAN: Color = Color::Cyan;
    pub const WHITE: Color = Color::White;

    // Bright variants
    pub const BRIGHT_BLACK: Color = Color::DarkGray;
    pub const BRIGHT_RED: Color = Color::LightRed;
    pub const BRIGHT_GREEN: Color = Color::LightGreen;
    pub const BRIGHT_YELLOW: Color = Color::LightYellow;
    pub const BRIGHT_BLUE: Color = Color::LightBlue;
    pub const BRIGHT_MAGENTA: Color = Color::LightMagenta;
    pub const BRIGHT_CYAN: Color = Color::LightCyan;
    pub const BRIGHT_WHITE: Color = Color::Gray;
}

/// Color utility functions
impl ColorPalette {
    /// Create a high contrast variant of the palette
    pub fn high_contrast(&self) -> Self {
        Self {
            primary: self.primary.clone(),
            semantic: SemanticColors {
                success: colors::GREEN_400,
                success_light: colors::GREEN_300,
                error: colors::RED_400,
                error_light: colors::RED_300,
                warning: colors::YELLOW_400,
                warning_light: colors::YELLOW_300,
                info: colors::BLUE_400,
                info_light: colors::BLUE_300,
            },
            backgrounds: BackgroundColors {
                primary: colors::BLACK,
                secondary: colors::GRAY_900,
                tertiary: colors::GRAY_800,
                overlay: Color::Rgb(0, 0, 0), // Semi-transparent black
                active: colors::GRAY_700,
                hover: colors::GRAY_800,
            },
            text: TextColors {
                primary: colors::WHITE,
                secondary: colors::GRAY_200,
                tertiary: colors::GRAY_400,
                inverted: colors::BLACK,
                muted: colors::GRAY_500,
            },
            syntax: self.syntax.clone(),
            accents: self.accents.clone(),
        }
    }

    /// Create a colorblind-friendly variant
    pub fn colorblind_friendly(&self) -> Self {
        Self {
            primary: self.primary.clone(),
            semantic: SemanticColors {
                // Use blue/orange instead of red/green
                success: colors::BLUE_500,
                success_light: colors::BLUE_400,
                error: Color::Rgb(255, 165, 0), // Orange instead of red
                error_light: Color::Rgb(255, 200, 100),
                warning: colors::YELLOW_500,
                warning_light: colors::YELLOW_400,
                info: colors::PURPLE_500,
                info_light: colors::PURPLE_400,
            },
            backgrounds: self.backgrounds.clone(),
            text: self.text.clone(),
            syntax: SyntaxColors {
                keyword: colors::BLUE_400,
                string: Color::Rgb(255, 165, 0), // Orange
                number: colors::CYAN_400,
                comment: colors::GRAY_500,
                function: colors::PURPLE_400,
                variable: self.text.primary,
                type_name: colors::YELLOW_400,
                operator: colors::CYAN_300,
                punctuation: colors::GRAY_400,
            },
            accents: AccentColors {
                progress: colors::BLUE_500,
                cursor: colors::YELLOW_400,
                selection: colors::BLUE_800,
                border_normal: colors::GRAY_600,
                border_focus: colors::BLUE_400,
                border_error: Color::Rgb(255, 165, 0),
                chart_primary: colors::BLUE_500,
                chart_secondary: colors::PURPLE_500,
            },
        }
    }

    /// Check if a color is light (for contrast calculations)
    pub fn is_light_color(color: Color) -> bool {
        match color {
            Color::Rgb(r, g, b) => {
                // Calculate relative luminance
                let r = r as f32 / 255.0;
                let g = g as f32 / 255.0;
                let b = b as f32 / 255.0;
                let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                luminance > 0.5
            }
            // Assume ANSI colors based on common conventions
            Color::White
            | Color::LightRed
            | Color::LightGreen
            | Color::LightYellow
            | Color::LightBlue
            | Color::LightMagenta
            | Color::LightCyan
            | Color::Gray => true,
            _ => false,
        }
    }

    /// Get appropriate text color for a background
    pub fn text_for_background(&self, bg_color: Color) -> Color {
        if Self::is_light_color(bg_color) {
            self.text.inverted // Dark text on light background
        } else {
            self.text.primary // Light text on dark background
        }
    }
}

/// Default color palette implementation
impl Default for ColorPalette {
    fn default() -> Self {
        Self {
            primary: PrimaryColors {
                brand: colors::BLUE_600,
                brand_secondary: colors::CYAN_600,
                brand_light: colors::BLUE_400,
                brand_dark: colors::BLUE_800,
            },
            semantic: SemanticColors {
                success: colors::GREEN_500,
                success_light: colors::GREEN_400,
                error: colors::RED_500,
                error_light: colors::RED_400,
                warning: colors::YELLOW_500,
                warning_light: colors::YELLOW_400,
                info: colors::BLUE_500,
                info_light: colors::BLUE_400,
            },
            backgrounds: BackgroundColors {
                primary: colors::GRAY_900,
                secondary: colors::GRAY_800,
                tertiary: colors::GRAY_700,
                overlay: Color::Rgb(0, 0, 0), // Semi-transparent
                active: colors::GRAY_600,
                hover: colors::GRAY_700,
            },
            text: TextColors {
                primary: colors::WHITE,
                secondary: colors::GRAY_300,
                tertiary: colors::GRAY_500,
                inverted: colors::BLACK,
                muted: colors::GRAY_600,
            },
            syntax: SyntaxColors {
                keyword: colors::PURPLE_400,
                string: colors::GREEN_400,
                number: colors::CYAN_400,
                comment: colors::GRAY_500,
                function: colors::BLUE_400,
                variable: colors::WHITE,
                type_name: colors::YELLOW_400,
                operator: colors::CYAN_300,
                punctuation: colors::GRAY_400,
            },
            accents: AccentColors {
                progress: colors::GREEN_500,
                cursor: colors::YELLOW_400,
                selection: colors::BLUE_700,
                border_normal: colors::GRAY_600,
                border_focus: colors::BLUE_500,
                border_error: colors::RED_500,
                chart_primary: colors::BLUE_500,
                chart_secondary: colors::CYAN_500,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_palette_creation() {
        let palette = ColorPalette::default();
        assert_eq!(palette.primary.brand, colors::BLUE_600);
        assert_eq!(palette.semantic.success, colors::GREEN_500);
    }

    #[test]
    fn test_high_contrast_variant() {
        let palette = ColorPalette::default();
        let high_contrast = palette.high_contrast();

        assert_eq!(high_contrast.backgrounds.primary, colors::BLACK);
        assert_eq!(high_contrast.text.primary, colors::WHITE);
    }

    #[test]
    fn test_colorblind_friendly_variant() {
        let palette = ColorPalette::default();
        let colorblind = palette.colorblind_friendly();

        // Should use blue/orange instead of red/green
        assert_eq!(colorblind.semantic.success, colors::BLUE_500);
        assert_ne!(colorblind.semantic.error, colors::RED_500);
    }

    #[test]
    fn test_light_color_detection() {
        assert!(ColorPalette::is_light_color(colors::WHITE));
        assert!(ColorPalette::is_light_color(colors::YELLOW_200));
        assert!(!ColorPalette::is_light_color(colors::BLACK));
        assert!(!ColorPalette::is_light_color(colors::GRAY_800));
    }

    #[test]
    fn test_text_for_background() {
        let palette = ColorPalette::default();

        let light_bg_text = palette.text_for_background(colors::WHITE);
        let dark_bg_text = palette.text_for_background(colors::BLACK);

        assert_eq!(light_bg_text, palette.text.inverted);
        assert_eq!(dark_bg_text, palette.text.primary);
    }
}
