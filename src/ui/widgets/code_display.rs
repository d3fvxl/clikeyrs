//! Code display widget for showing typing practice content
//!
//! Provides a simple code display with real-time typing feedback
//! and visual indicators for typing progress.

use crate::ui::theme::Theme;
use crate::ui::widgets::{create_block, Widget};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Paragraph, Widget as RatatuiWidget, Wrap},
};
use std::collections::HashMap;

/// Code display widget with typing feedback
pub struct CodeDisplayWidget {
    /// The complete text content
    content: String,
    /// Current typing position
    cursor_position: usize,
    /// Error tracking (position -> is_error)
    errors: HashMap<usize, bool>,
    /// Whether to show line numbers
    show_line_numbers: bool,
    /// Widget title
    title: Option<String>,
    /// Whether the widget is focused
    focused: bool,
}

impl CodeDisplayWidget {
    /// Create a new code display widget
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            cursor_position: 0,
            errors: HashMap::new(),
            show_line_numbers: false,
            title: None,
            focused: false,
        }
    }

    /// Set the typing cursor position
    pub fn set_cursor_position(&mut self, position: usize) -> &mut Self {
        self.cursor_position = position.min(self.content.chars().count());
        self
    }

    /// Record an error at the given position
    pub fn record_error(&mut self, position: usize, is_error: bool) -> &mut Self {
        if is_error {
            self.errors.insert(position, true);
        } else {
            self.errors.remove(&position);
        }
        self
    }

    /// Set whether to show line numbers
    pub fn show_line_numbers(&mut self, show: bool) -> &mut Self {
        self.show_line_numbers = show;
        self
    }

    /// Set widget title
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = Some(title.into());
        self
    }

    /// Set focus state
    pub fn set_focused(&mut self, focused: bool) -> &mut Self {
        self.focused = focused;
        self
    }

    /// Convert content to styled text with typing feedback
    fn create_styled_text(&self, theme: &Theme) -> Text<'_> {
        let chars: Vec<char> = self.content.chars().collect();
        let mut text_lines = Vec::new();
        let mut char_index = 0;

        // Split content into lines while preserving exact character positions
        let mut current_line_spans = Vec::new();

        // Add line number if enabled for first line
        if self.show_line_numbers {
            current_line_spans.push(Span::styled("    ", theme.typography.special.subtle));
        }

        for ch in chars.iter() {
            match *ch {
                '\n' => {
                    // Finish current line
                    text_lines.push(Line::from(current_line_spans.clone()));
                    current_line_spans.clear();

                    // Add line number for next line if enabled
                    if self.show_line_numbers {
                        current_line_spans
                            .push(Span::styled("    ", theme.typography.special.subtle));
                    }

                    char_index += 1;
                }
                '\t' => {
                    // Convert tab to 4 spaces for consistent display
                    let style = self.get_char_style(char_index, theme);
                    current_line_spans.push(Span::styled("    ", style));
                    char_index += 1;
                }
                _ => {
                    let style = self.get_char_style(char_index, theme);
                    current_line_spans.push(Span::styled(ch.to_string(), style));
                    char_index += 1;
                }
            }
        }

        // Add the last line if it exists
        if !current_line_spans.is_empty() || chars.is_empty() {
            text_lines.push(Line::from(current_line_spans));
        }

        // Ensure we don't have empty output
        if text_lines.is_empty() {
            text_lines.push(Line::from(vec![Span::styled(
                " ",
                theme.typography.code.pending,
            )]));
        }

        Text::from(text_lines)
    }

    /// Get the appropriate style for a character based on typing state
    fn get_char_style(&self, char_index: usize, theme: &Theme) -> Style {
        // Current cursor position
        if char_index == self.cursor_position {
            return theme.typography.code.cursor;
        }

        // Already typed characters
        if char_index < self.cursor_position {
            if self.errors.contains_key(&char_index) {
                theme.typography.code.error
            } else {
                theme.typography.code.correct
            }
        } else {
            // Future characters (not yet typed)
            theme.typography.code.pending
        }
    }

    /// Calculate typing progress as percentage
    pub fn progress_percentage(&self) -> f32 {
        let total_chars = self.content.chars().count();
        if total_chars == 0 {
            100.0
        } else {
            (self.cursor_position as f32 / total_chars as f32) * 100.0
        }
    }

    /// Get current typing accuracy
    pub fn accuracy_percentage(&self) -> f32 {
        if self.cursor_position == 0 {
            100.0
        } else {
            let error_count = self.errors.len() as f32;
            let typed_count = self.cursor_position as f32;
            ((typed_count - error_count) / typed_count * 100.0).max(0.0)
        }
    }

    /// Get error count in typed portion
    pub fn error_count(&self) -> usize {
        if self.cursor_position == 0 {
            return 0;
        }

        self.errors
            .keys()
            .filter(|&&pos| pos < self.cursor_position && pos < self.content.chars().count())
            .count()
    }
}

impl Widget for CodeDisplayWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let border_state = if self.focused {
            crate::ui::theme::BorderState::Focused
        } else {
            crate::ui::theme::BorderState::Normal
        };

        let block = create_block(self.title.as_deref(), border_state, theme);
        let inner_area = block.inner(area);

        // Render the block
        RatatuiWidget::render(block, area, buf);

        // Create styled text
        let styled_text = self.create_styled_text(theme);

        // Create paragraph with text
        let paragraph = Paragraph::new(styled_text)
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: false });

        // Render the paragraph
        RatatuiWidget::render(paragraph, inner_area, buf);
    }

    fn min_size(&self) -> (u16, u16) {
        (40, 10)
    }

    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        let line_count = self.content.lines().count() as u16;
        let desired_height = (line_count + 2).min(available.height); // +2 for borders
        (available.width, desired_height)
    }
}

/// Builder for code display widget
pub struct CodeDisplayBuilder {
    widget: CodeDisplayWidget,
}

impl CodeDisplayBuilder {
    /// Start building a code display widget
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            widget: CodeDisplayWidget::new(content),
        }
    }

    /// Set line numbers visibility
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.widget.show_line_numbers(show);
        self
    }

    /// Set widget title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.widget.title(title);
        self
    }

    /// Build the widget
    pub fn build(self) -> CodeDisplayWidget {
        self.widget
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_display_creation() {
        let widget = CodeDisplayWidget::new("fn main() {\n    println!(\"Hello\");\n}");
        assert_eq!(widget.cursor_position, 0);
        assert!(!widget.show_line_numbers);
    }

    #[test]
    fn test_cursor_position_update() {
        let mut widget = CodeDisplayWidget::new("hello world");
        widget.set_cursor_position(5);
        assert_eq!(widget.cursor_position, 5);

        // Test bounds checking
        widget.set_cursor_position(100);
        assert_eq!(widget.cursor_position, 11); // Character count of "hello world"
    }

    #[test]
    fn test_error_recording() {
        let mut widget = CodeDisplayWidget::new("test");
        widget.record_error(1, true);
        assert!(widget.errors.contains_key(&1));

        widget.record_error(1, false);
        assert!(!widget.errors.contains_key(&1));
    }

    #[test]
    fn test_progress_calculation() {
        let mut widget = CodeDisplayWidget::new("hello");
        assert_eq!(widget.progress_percentage(), 0.0);

        widget.set_cursor_position(2);
        assert_eq!(widget.progress_percentage(), 40.0); // 2/5 * 100

        widget.set_cursor_position(5);
        assert_eq!(widget.progress_percentage(), 100.0);
    }

    #[test]
    fn test_tab_handling() {
        let widget = CodeDisplayWidget::new("fn main() {\n\tprintln!(\"Hello\");\n}");
        let theme = crate::ui::theme::presets::dark_theme();
        let text = widget.create_styled_text(&theme);

        // Tab should be converted to 4 spaces in display
        assert!(!text.lines.is_empty());
    }

    #[test]
    fn test_newline_handling() {
        let mut widget = CodeDisplayWidget::new("line1\nline2\nline3");

        // Should handle character positions correctly across newlines
        widget.set_cursor_position(6); // Should be at start of "line2"
        assert_eq!(widget.cursor_position, 6);

        let total_chars = "line1\nline2\nline3".chars().count();
        assert_eq!(widget.content.chars().count(), total_chars);
    }

    #[test]
    fn test_accuracy_calculation() {
        let mut widget = CodeDisplayWidget::new("hello");
        widget.set_cursor_position(5);
        assert_eq!(widget.accuracy_percentage(), 100.0);

        widget.record_error(2, true);
        assert_eq!(widget.accuracy_percentage(), 80.0); // (5-1)/5 * 100
    }

    #[test]
    fn test_builder_pattern() {
        let widget = CodeDisplayBuilder::new("code")
            .line_numbers(true)
            .title("Test Code")
            .build();

        assert!(widget.show_line_numbers);
        assert_eq!(widget.title, Some("Test Code".to_string()));
    }

    /// Collect the symbols of a buffer row into a plain string
    fn buffer_row(buf: &Buffer, y: u16) -> String {
        let area = buf.area;
        (area.x..area.x + area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect()
    }

    /// Check whether the buffer contains the given text on any row
    fn buffer_contains(buf: &Buffer, needle: &str) -> bool {
        let area = buf.area;
        (area.y..area.y + area.height).any(|y| buffer_row(buf, y).contains(needle))
    }

    #[test]
    fn test_char_styles_by_typing_state() {
        let theme = crate::ui::theme::Theme::default();
        let mut widget = CodeDisplayWidget::new("abcd");
        widget.set_cursor_position(2);
        widget.record_error(0, true);

        // Typed with error
        assert_eq!(
            widget.get_char_style(0, &theme),
            theme.typography.code.error
        );
        // Typed correctly
        assert_eq!(
            widget.get_char_style(1, &theme),
            theme.typography.code.correct
        );
        // Cursor position
        assert_eq!(
            widget.get_char_style(2, &theme),
            theme.typography.code.cursor
        );
        // Not yet typed
        assert_eq!(
            widget.get_char_style(3, &theme),
            theme.typography.code.pending
        );
    }

    #[test]
    fn test_empty_content() {
        let widget = CodeDisplayWidget::new("");
        assert_eq!(widget.progress_percentage(), 100.0);
        assert_eq!(widget.accuracy_percentage(), 100.0);
        assert_eq!(widget.error_count(), 0);

        // Empty content still produces a placeholder line
        let theme = crate::ui::theme::Theme::default();
        let text = widget.create_styled_text(&theme);
        assert_eq!(text.lines.len(), 1);
    }

    #[test]
    fn test_error_count_filters_untyped_positions() {
        let mut widget = CodeDisplayWidget::new("hello");
        widget.record_error(1, true);
        widget.record_error(4, true);

        // Nothing typed yet
        assert_eq!(widget.error_count(), 0);

        // Only errors before the cursor count
        widget.set_cursor_position(3);
        assert_eq!(widget.error_count(), 1);

        widget.set_cursor_position(5);
        assert_eq!(widget.error_count(), 2);
    }

    #[test]
    fn test_render_focused_with_title() {
        let theme = crate::ui::theme::Theme::default();
        let mut widget = CodeDisplayWidget::new("fn main() {}");
        widget
            .title("Practice")
            .set_focused(true)
            .set_cursor_position(3);

        let area = Rect::new(0, 0, 30, 5);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Practice"));
        assert!(buffer_contains(&buf, "fn main() {}"));
    }

    #[test]
    fn test_render_unfocused_multiline_with_line_numbers() {
        let theme = crate::ui::theme::Theme::default();
        let mut widget = CodeDisplayWidget::new("let a = 1;\n\tlet b = 2;");
        widget.show_line_numbers(true);

        let area = Rect::new(0, 0, 30, 6);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "let a = 1;"));
        // Tab is displayed as four spaces after the line-number gutter
        assert!(buffer_contains(&buf, "let b = 2;"));
    }

    #[test]
    fn test_preferred_size_follows_content() {
        let widget = CodeDisplayWidget::new("one\ntwo\nthree");
        let available = Rect::new(0, 0, 80, 24);
        assert_eq!(widget.preferred_size(available), (80, 5)); // 3 lines + borders

        let tall = CodeDisplayWidget::new("a\n".repeat(50));
        assert_eq!(tall.preferred_size(available), (80, 24)); // Clamped to available

        assert_eq!(widget.min_size(), (40, 10));
    }
}
