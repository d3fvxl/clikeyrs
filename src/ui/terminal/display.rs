//! Display manager for screen layout and content positioning
//!
//! Handles screen layout calculations, content positioning, and manages
//! the overall display structure for the terminal UI.

use crate::config::UiConfig;
use std::io;

use super::manager::TerminalManager;
use super::renderer::{CharState, TextRenderer, TextStyle};

/// Display manager for handling screen layout and content positioning
pub struct DisplayManager<'a> {
    pub terminal: &'a TerminalManager,
    renderer: TextRenderer<'a>,
    layout: ScreenLayout,
}

impl<'a> DisplayManager<'a> {
    /// Create a new display manager
    pub fn new(terminal: &'a TerminalManager, config: &'a UiConfig) -> io::Result<Self> {
        let (width, height) = terminal.size()?;
        let layout = ScreenLayout::calculate(width, height);
        let renderer = TextRenderer::new(terminal, config);

        Ok(Self {
            terminal,
            renderer,
            layout,
        })
    }

    /// Update layout based on current terminal size
    pub fn update_layout(&mut self) -> io::Result<()> {
        let (width, height) = self.terminal.size()?;
        self.layout = ScreenLayout::calculate(width, height);
        Ok(())
    }

    /// Clear the entire screen
    pub fn clear(&self) -> io::Result<()> {
        self.terminal.clear_screen()
    }

    /// Display the main title
    pub fn display_title(&self, title: &str) -> io::Result<()> {
        self.renderer.render_centered_text(
            self.layout.title_y,
            title,
            TextStyle::Title,
            self.layout.width,
        )
    }

    /// Display code content with typing progress
    pub fn display_code_block(
        &self,
        text: &str,
        typed_position: usize,
        errors: &[bool],
    ) -> io::Result<()> {
        let lines: Vec<&str> = text.lines().collect();
        let mut char_index = 0;

        for (line_num, line) in lines.iter().enumerate() {
            let y = self.layout.content_start_y + line_num as u16;

            // Stop if we exceed available content area
            if y > self.layout.content_end_y {
                break;
            }

            let line_chars: Vec<char> = line.chars().collect();
            let char_states = self.calculate_char_states(&line_chars, char_index, typed_position, errors);

            // Center the line horizontally
            let line_width = line_chars.len() as u16;
            let x = if line_width < self.layout.content_width {
                self.layout.content_start_x + (self.layout.content_width - line_width) / 2
            } else {
                self.layout.content_start_x
            };

            self.renderer.render_typed_line(x, y, &line_chars, &char_states)?;

            char_index += line_chars.len();

            // Account for newline character if not the last line
            if line_num < lines.len() - 1 {
                char_index += 1;
            }
        }

        Ok(())
    }

    /// Display statistics bar at the bottom
    pub fn display_stats(
        &self,
        elapsed_minutes: u32,
        elapsed_seconds: u32,
        chars_typed: usize,
        errors: usize,
        accuracy: u32,
        wpm: f64,
    ) -> io::Result<()> {
        let stats_text = format!(
            "Time: {:02}:{:02} | Chars: {} | Errors: {} | Accuracy: {}% | WPM: {:.0}",
            elapsed_minutes, elapsed_seconds, chars_typed, errors, accuracy, wpm
        );

        self.renderer.render_centered_text(
            self.layout.stats_y,
            &stats_text,
            TextStyle::Stats,
            self.layout.width,
        )
    }

    /// Display progress bar
    pub fn display_progress(&self, progress: f32) -> io::Result<()> {
        let progress_width = self.layout.width.saturating_sub(20);
        let progress_x = (self.layout.width - progress_width) / 2;

        self.renderer.render_progress_bar(
            progress_x,
            self.layout.progress_y,
            progress_width,
            progress,
            TextStyle::Success,
        )
    }

    /// Display completion summary
    pub fn display_completion_summary(
        &self,
        results: &CompletionResults,
    ) -> io::Result<()> {
        self.clear()?;

        // Title
        self.renderer.render_centered_text(
            self.layout.height / 4,
            "🎉 Block Completed!",
            TextStyle::Success,
            self.layout.width,
        )?;

        // Results
        let results_start_y = self.layout.height / 3;
        let results = [
            format!("Characters typed: {}", results.chars_typed),
            format!("Errors: {}", results.errors),
            format!("Accuracy: {:.1}%", results.accuracy),
            format!("WPM: {:.1}", results.wpm),
            format!("Time: {:.1}s", results.time_seconds),
        ];

        for (i, result_text) in results.iter().enumerate() {
            let y = results_start_y + i as u16;
            let style = if result_text.contains("Accuracy") || result_text.contains("WPM") {
                TextStyle::Stats
            } else {
                TextStyle::Normal
            };

            self.renderer.render_centered_text(y, result_text, style, self.layout.width)?;
        }

        // Continue prompt
        self.renderer.render_centered_text(
            results_start_y + results.len() as u16 + 2,
            "Press any key to continue...",
            TextStyle::Subtle,
            self.layout.width,
        )?;

        self.terminal.flush()
    }

    /// Get current screen layout
    pub fn layout(&self) -> &ScreenLayout {
        &self.layout
    }

    /// Flush terminal output
    pub fn flush(&self) -> io::Result<()> {
        self.terminal.flush()
    }

    /// Calculate character states for a line
    fn calculate_char_states(
        &self,
        line_chars: &[char],
        line_start_index: usize,
        typed_position: usize,
        errors: &[bool],
    ) -> Vec<CharState> {
        line_chars
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let global_index = line_start_index + i;

                if global_index < typed_position {
                    // Already typed
                    if global_index < errors.len() && errors[global_index] {
                        CharState::Error
                    } else {
                        CharState::Correct
                    }
                } else if global_index == typed_position {
                    // Current position
                    CharState::Current
                } else {
                    // Not yet typed
                    CharState::Upcoming
                }
            })
            .collect()
    }
}

/// Screen layout calculations and positioning
#[derive(Debug, Clone)]
pub struct ScreenLayout {
    pub width: u16,
    pub height: u16,
    pub title_y: u16,
    pub content_start_y: u16,
    pub content_end_y: u16,
    pub content_start_x: u16,
    pub content_width: u16,
    pub progress_y: u16,
    pub stats_y: u16,
}

impl ScreenLayout {
    /// Calculate layout for given terminal dimensions
    pub fn calculate(width: u16, height: u16) -> Self {
        let title_y = 2;
        let content_margin = 2;
        let stats_height = 2;

        let content_start_y = title_y + 3;
        let content_end_y = height.saturating_sub(stats_height + 2);
        let content_start_x = content_margin;
        let content_width = width.saturating_sub(content_margin * 2);

        let progress_y = content_end_y + 1;
        let stats_y = height.saturating_sub(2);

        Self {
            width,
            height,
            title_y,
            content_start_y,
            content_end_y,
            content_start_x,
            content_width,
            progress_y,
            stats_y,
        }
    }

    /// Check if layout has sufficient space for content
    pub fn has_sufficient_space(&self) -> bool {
        self.content_end_y > self.content_start_y + 2 && self.content_width > 20
    }

    /// Get available content height
    pub fn content_height(&self) -> u16 {
        self.content_end_y.saturating_sub(self.content_start_y)
    }
}

/// Results for completion display
pub struct CompletionResults {
    pub chars_typed: usize,
    pub errors: usize,
    pub accuracy: f64,
    pub wpm: f64,
    pub time_seconds: f64,
}

impl CompletionResults {
    pub fn new(
        chars_typed: usize,
        errors: usize,
        accuracy: f64,
        wpm: f64,
        time_seconds: f64,
    ) -> Self {
        Self {
            chars_typed,
            errors,
            accuracy,
            wpm,
            time_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_layout_calculation() {
        let layout = ScreenLayout::calculate(80, 24);

        assert_eq!(layout.width, 80);
        assert_eq!(layout.height, 24);
        assert!(layout.content_start_y > layout.title_y);
        assert!(layout.content_end_y > layout.content_start_y);
        assert!(layout.stats_y > layout.content_end_y);
    }

    #[test]
    fn test_sufficient_space() {
        let good_layout = ScreenLayout::calculate(80, 24);
        assert!(good_layout.has_sufficient_space());

        let bad_layout = ScreenLayout::calculate(10, 5);
        assert!(!bad_layout.has_sufficient_space());
    }

    #[test]
    fn test_completion_results() {
        let results = CompletionResults::new(100, 5, 95.0, 45.0, 120.0);
        assert_eq!(results.chars_typed, 100);
        assert_eq!(results.errors, 5);
        assert_eq!(results.accuracy, 95.0);
    }
}
