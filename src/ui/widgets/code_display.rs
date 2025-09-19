//! Code display widget for showing typing practice content
//!
//! Provides a sophisticated code display with real-time typing feedback,
//! syntax highlighting, and visual indicators for typing progress.

use crate::ui::theme::Theme;
use crate::ui::widgets::{create_block, Widget};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap, Widget as RatatuiWidget},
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
    /// Whether to enable syntax highlighting
    enable_syntax_highlighting: bool,
    /// Maximum lines to display (for scrolling)
    max_lines: Option<usize>,
    /// Current scroll offset
    scroll_offset: usize,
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
            show_line_numbers: true,
            enable_syntax_highlighting: true,
            max_lines: None,
            scroll_offset: 0,
            title: None,
            focused: false,
        }
    }

    /// Set the typing cursor position
    pub fn set_cursor_position(&mut self, position: usize) -> &mut Self {
        self.cursor_position = position.min(self.content.len());
        self.update_scroll();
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

    /// Enable or disable syntax highlighting
    pub fn enable_syntax_highlighting(&mut self, enable: bool) -> &mut Self {
        self.enable_syntax_highlighting = enable;
        self
    }

    /// Set maximum number of lines to display
    pub fn max_lines(&mut self, lines: usize) -> &mut Self {
        self.max_lines = Some(lines);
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

    /// Update scroll position based on cursor
    fn update_scroll(&mut self) {
        if let Some(max_lines) = self.max_lines {
            let cursor_line = self.get_cursor_line();
            let total_lines = self.content.lines().count();
            let visible_start = self.scroll_offset;
            let visible_end = self.scroll_offset + max_lines;

            // Scroll down if cursor is below visible area
            if cursor_line >= visible_end {
                self.scroll_offset = cursor_line.saturating_sub(max_lines.saturating_sub(1));
                // Ensure we don't scroll past the end
                if self.scroll_offset + max_lines > total_lines {
                    self.scroll_offset = total_lines.saturating_sub(max_lines);
                }
            }
            // Scroll up if cursor is above visible area
            else if cursor_line < visible_start {
                self.scroll_offset = cursor_line;
            }
        }
    }

    /// Get the line number where the cursor is located
    fn get_cursor_line(&self) -> usize {
        self.content[..self.cursor_position]
            .chars()
            .filter(|&c| c == '\n')
            .count()
    }

    /// Convert content to styled text with typing feedback
    fn create_styled_text(&self, theme: &Theme, available_width: u16) -> Text {
        let chars: Vec<char> = self.content.chars().collect();
        let lines = self.content.lines().collect::<Vec<&str>>();

        let mut text_lines = Vec::new();
        let mut char_index = 0;

        let visible_lines = if let Some(max_lines) = self.max_lines {
            let end_line = (self.scroll_offset + max_lines).min(lines.len());
            &lines[self.scroll_offset..end_line]
        } else {
            &lines[..]
        };

        // Skip characters in lines before scroll offset
        let mut line_counter = 0;
        while line_counter < self.scroll_offset && line_counter < lines.len() {
            char_index += lines[line_counter].len() + 1; // +1 for newline
            line_counter += 1;
        }

        for (line_idx, line) in visible_lines.iter().enumerate() {
            let mut spans = Vec::new();

            // Add line number if enabled
            if self.show_line_numbers {
                let line_num = self.scroll_offset + line_idx + 1;
                let line_num_width = 4;
                spans.push(Span::styled(
                    format!("{:width$} ", line_num, width = line_num_width),
                    theme.typography.special.subtle,
                ));
            }

            // Process each character in the line
            let line_chars: Vec<char> = line.chars().collect();
            for (char_idx, &ch) in line_chars.iter().enumerate() {
                let global_char_index = char_index + char_idx;
                let style = self.get_char_style(global_char_index, ch, theme);
                spans.push(Span::styled(ch.to_string(), style));
            }

            text_lines.push(Line::from(spans));
            if char_index < chars.len() {
                char_index += line.len() + 1; // +1 for newline
            }
        }

        // Ensure we don't exceed bounds
        if text_lines.is_empty() {
            text_lines.push(Line::from(vec![Span::styled(" ", theme.typography.code.pending)]));
        }

        Text::from(text_lines)
    }

    /// Get the appropriate style for a character based on typing state
    fn get_char_style(&self, char_index: usize, ch: char, theme: &Theme) -> Style {
        // Bounds check
        if char_index >= self.content.chars().count() {
            return theme.typography.code.pending;
        }

        // Current cursor position
        if char_index == self.cursor_position {
            return theme.typography.code.cursor;
        }

        // Already typed characters
        if char_index < self.cursor_position {
            if self.errors.contains_key(&char_index) {
                return theme.typography.code.error;
            } else {
                if self.enable_syntax_highlighting {
                    return self.get_syntax_style(ch, theme);
                } else {
                    return theme.typography.code.correct;
                }
            }
        }

        // Future characters (not yet typed)
        if self.enable_syntax_highlighting {
            self.get_syntax_style(ch, theme)
        } else {
            theme.typography.code.pending
        }
    }

    /// Get syntax highlighting style for a character
    fn get_syntax_style(&self, ch: char, theme: &Theme) -> Style {
        // This is a simplified approach - in reality, you'd need proper tokenization
        match ch {
            // Keywords and operators (simplified)
            'f' | 'l' | 'i' | 'm' | 'c' | 'p' | 'r' | 't' | 'u' | 'w' | 's' => {
                // This is a simplified approach - in reality, you'd need proper tokenization
                Style::default().fg(theme.colors.syntax.keyword)
            }
            '"' | '\'' => Style::default().fg(theme.colors.syntax.string),
            '0'..='9' => Style::default().fg(theme.colors.syntax.number),
            '+' | '-' | '*' | '/' | '=' | '<' | '>' | '!' | '&' | '|' => {
                Style::default().fg(theme.colors.syntax.operator)
            }
            '(' | ')' | '[' | ']' | '{' | '}' | ';' | ',' | '.' => {
                Style::default().fg(theme.colors.syntax.punctuation)
            }
            _ => theme.typography.code.normal,
        }
    }

    /// Calculate typing progress as percentage
    pub fn progress_percentage(&self) -> f32 {
        if self.content.is_empty() {
            100.0
        } else {
            (self.cursor_position as f32 / self.content.len() as f32) * 100.0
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
        let styled_text = self.create_styled_text(theme, inner_area.width);

        // Create paragraph with text
        let paragraph = Paragraph::new(styled_text)
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: false });

        // Render the paragraph
        RatatuiWidget::render(paragraph, inner_area, buf);

        // Add scroll indicator if scrolling is active
        if self.scroll_offset > 0 || self.max_lines.is_some() {
            let total_lines = self.content.lines().count();
            if let Some(max_lines) = self.max_lines {
                if total_lines > max_lines {
                    let scroll_indicator = if self.scroll_offset > 0 { "↑" } else { " " };
                    let scroll_style = theme.typography.special.subtle;

                    // Render scroll indicator in top-right corner
                    if area.width > 0 && area.height > 0 {
                        buf.get_mut(area.x + area.width - 2, area.y + 1)
                            .set_symbol(scroll_indicator)
                            .set_style(scroll_style);
                    }

                    let has_more = self.scroll_offset + max_lines < total_lines;
                    if has_more {
                        let down_indicator = "↓";
                        if area.width > 0 && area.height > 2 {
                            buf.get_mut(area.x + area.width - 2, area.y + area.height - 2)
                                .set_symbol(down_indicator)
                                .set_style(scroll_style);
                        }
                    }
                }
            }
        }
    }

    fn min_size(&self) -> (u16, u16) {
        let width = if self.show_line_numbers { 50 } else { 40 };
        let height = if let Some(max_lines) = self.max_lines {
            (max_lines as u16).min(20) + 2 // +2 for borders
        } else {
            10
        };
        (width, height)
    }

    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        let line_count = self.content.lines().count() as u16;
        let desired_height = if let Some(max_lines) = self.max_lines {
            (max_lines as u16).min(line_count).min(available.height)
        } else {
            line_count.min(available.height)
        } + 2; // +2 for borders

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

    /// Set syntax highlighting
    pub fn syntax_highlighting(mut self, enable: bool) -> Self {
        self.widget.enable_syntax_highlighting(enable);
        self
    }

    /// Set maximum visible lines
    pub fn max_lines(mut self, lines: usize) -> Self {
        self.widget.max_lines(lines);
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
    use crate::ui::theme::Theme;

    #[test]
    fn test_code_display_creation() {
        let widget = CodeDisplayWidget::new("fn main() {\n    println!(\"Hello\");\n}");
        assert_eq!(widget.cursor_position, 0);
        assert!(widget.show_line_numbers);
        assert!(widget.enable_syntax_highlighting);
    }

    #[test]
    fn test_cursor_position_update() {
        let mut widget = CodeDisplayWidget::new("hello world");
        widget.set_cursor_position(5);
        assert_eq!(widget.cursor_position, 5);

        // Test bounds checking
        widget.set_cursor_position(100);
        assert_eq!(widget.cursor_position, 11); // Length of "hello world"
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
            .line_numbers(false)
            .syntax_highlighting(false)
            .max_lines(10)
            .title("Test Code")
            .build();

        assert!(!widget.show_line_numbers);
        assert!(!widget.enable_syntax_highlighting);
        assert_eq!(widget.max_lines, Some(10));
        assert_eq!(widget.title, Some("Test Code".to_string()));
    }

    #[test]
    fn test_cursor_line_calculation() {
        let widget = CodeDisplayWidget::new("line1\nline2\nline3");
        assert_eq!(widget.get_cursor_line(), 0);

        let mut widget = widget;
        widget.set_cursor_position(6); // Start of "line2"
        assert_eq!(widget.get_cursor_line(), 1);

        widget.set_cursor_position(12); // Start of "line3"
        assert_eq!(widget.get_cursor_line(), 2);
    }
}
