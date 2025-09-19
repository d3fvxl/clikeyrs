//! Text renderer for colored text output and formatting
//!
//! Handles text rendering with colors, formatting, and positioning.
//! Provides a clean interface for displaying different types of content
//! with appropriate styling.

use crate::config::UiConfig;
use crossterm::style::Color;
use std::io;

use super::manager::TerminalManager;

/// Text renderer for colored and formatted output
pub struct TextRenderer<'a> {
    terminal: &'a TerminalManager,
    config: &'a UiConfig,
}

impl<'a> TextRenderer<'a> {
    /// Create a new text renderer
    pub fn new(terminal: &'a TerminalManager, config: &'a UiConfig) -> Self {
        Self { terminal, config }
    }

    /// Render text with automatic color selection based on content type
    pub fn render_text(&self, text: &str, style: TextStyle) -> io::Result<()> {
        let color = self.get_color_for_style(style);
        self.terminal.print_colored(text, color)
    }

    /// Render text at specific position
    pub fn render_text_at(&self, x: u16, y: u16, text: &str, style: TextStyle) -> io::Result<()> {
        self.terminal.move_cursor(x, y)?;
        self.render_text(text, style)
    }

    /// Render a character with typing feedback colors
    pub fn render_typed_char(&self, ch: char, state: CharState) -> io::Result<()> {
        let color = match state {
            CharState::Correct => self.get_color_for_style(TextStyle::Correct),
            CharState::Error => self.get_color_for_style(TextStyle::Error),
            CharState::Current => self.get_color_for_style(TextStyle::Current),
            CharState::Upcoming => self.get_color_for_style(TextStyle::Upcoming),
        };

        self.terminal.print_colored(&ch.to_string(), color)
    }

    /// Render a line of text with mixed character states
    pub fn render_typed_line(
        &self,
        x: u16,
        y: u16,
        chars: &[char],
        states: &[CharState],
    ) -> io::Result<()> {
        self.terminal.move_cursor(x, y)?;

        for (i, &ch) in chars.iter().enumerate() {
            let state = states.get(i).unwrap_or(&CharState::Upcoming);
            self.render_typed_char(ch, *state)?;
        }

        Ok(())
    }

    /// Render centered text
    pub fn render_centered_text(
        &self,
        y: u16,
        text: &str,
        style: TextStyle,
        terminal_width: u16,
    ) -> io::Result<()> {
        let text_width = text.chars().count() as u16;
        let x = if text_width < terminal_width {
            (terminal_width - text_width) / 2
        } else {
            0
        };

        self.render_text_at(x, y, text, style)
    }

    /// Render a box/border around content
    pub fn render_box(
        &self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        style: TextStyle,
    ) -> io::Result<()> {
        let color = self.get_color_for_style(style);

        // Top border
        self.terminal.move_cursor(x, y)?;
        self.terminal.print_colored(&"─".repeat(width as usize), color)?;

        // Side borders
        for row in 1..height - 1 {
            self.terminal.move_cursor(x, y + row)?;
            self.terminal.print_colored("│", color)?;
            self.terminal.move_cursor(x + width - 1, y + row)?;
            self.terminal.print_colored("│", color)?;
        }

        // Bottom border
        if height > 1 {
            self.terminal.move_cursor(x, y + height - 1)?;
            self.terminal.print_colored(&"─".repeat(width as usize), color)?;
        }

        Ok(())
    }

    /// Render progress bar
    pub fn render_progress_bar(
        &self,
        x: u16,
        y: u16,
        width: u16,
        progress: f32, // 0.0 to 1.0
        style: TextStyle,
    ) -> io::Result<()> {
        self.terminal.move_cursor(x, y)?;

        let filled_width = ((width as f32) * progress) as u16;
        let empty_width = width - filled_width;

        // Render filled portion
        if filled_width > 0 {
            let color = self.get_color_for_style(style);
            self.terminal.print_colored(&"█".repeat(filled_width as usize), color)?;
        }

        // Render empty portion
        if empty_width > 0 {
            let color = self.get_color_for_style(TextStyle::Subtle);
            self.terminal.print_colored(&"░".repeat(empty_width as usize), color)?;
        }

        Ok(())
    }

    /// Get color for a text style based on configuration
    fn get_color_for_style(&self, style: TextStyle) -> Color {
        if !self.config.use_colors {
            return Color::White;
        }

        match style {
            TextStyle::Title => Color::Cyan,
            TextStyle::Correct => Color::Green,
            TextStyle::Error => Color::Red,
            TextStyle::Current => Color::Yellow,
            TextStyle::Upcoming => Color::DarkGrey,
            TextStyle::Stats => Color::Cyan,
            TextStyle::Success => Color::Green,
            TextStyle::Warning => Color::Yellow,
            TextStyle::Info => Color::Blue,
            TextStyle::Subtle => Color::DarkGrey,
            TextStyle::Normal => Color::White,
        }
    }
}

/// Text styling options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextStyle {
    /// Title/header text
    Title,
    /// Correctly typed characters
    Correct,
    /// Incorrectly typed characters
    Error,
    /// Current typing position
    Current,
    /// Characters not yet typed
    Upcoming,
    /// Statistics and metrics
    Stats,
    /// Success messages
    Success,
    /// Warning messages
    Warning,
    /// Information messages
    Info,
    /// Subtle/secondary text
    Subtle,
    /// Normal text
    Normal,
}

/// State of a character during typing
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CharState {
    /// Character was typed correctly
    Correct,
    /// Character was typed incorrectly
    Error,
    /// Current character to type
    Current,
    /// Character not yet reached
    Upcoming,
}

/// Helper for building formatted text output
pub struct TextBuilder {
    segments: Vec<(String, TextStyle)>,
}

impl TextBuilder {
    /// Create a new text builder
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
        }
    }

    /// Add text with a specific style
    pub fn add(mut self, text: &str, style: TextStyle) -> Self {
        self.segments.push((text.to_string(), style));
        self
    }

    /// Add normal text
    pub fn text(self, text: &str) -> Self {
        self.add(text, TextStyle::Normal)
    }

    /// Add title text
    pub fn title(self, text: &str) -> Self {
        self.add(text, TextStyle::Title)
    }

    /// Add stats text
    pub fn stats(self, text: &str) -> Self {
        self.add(text, TextStyle::Stats)
    }

    /// Add success text
    pub fn success(self, text: &str) -> Self {
        self.add(text, TextStyle::Success)
    }

    /// Add error text
    pub fn error(self, text: &str) -> Self {
        self.add(text, TextStyle::Error)
    }

    /// Render all segments at current cursor position
    pub fn render(self, renderer: &TextRenderer) -> io::Result<()> {
        for (text, style) in self.segments {
            renderer.render_text(&text, style)?;
        }
        Ok(())
    }

    /// Render all segments at specific position
    pub fn render_at(self, renderer: &TextRenderer, x: u16, y: u16) -> io::Result<()> {
        renderer.terminal.move_cursor(x, y)?;
        self.render(renderer)
    }

    /// Get total text length (for centering calculations)
    pub fn total_length(&self) -> usize {
        self.segments.iter().map(|(text, _)| text.len()).sum()
    }
}

impl Default for TextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_builder() {
        let builder = TextBuilder::new()
            .title("Hello")
            .text(" ")
            .success("World");

        assert_eq!(builder.total_length(), 11);
        assert_eq!(builder.segments.len(), 3);
    }

    #[test]
    fn test_char_states() {
        assert_eq!(CharState::Correct, CharState::Correct);
        assert_ne!(CharState::Error, CharState::Correct);
    }
}
