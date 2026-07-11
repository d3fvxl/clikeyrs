//! Progress indicator widget for visual progress feedback
//!
//! Provides simple progress indicators with linear bars and percentage display.

use crate::ui::theme::Theme;
use crate::ui::widgets::{create_block, Widget};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget as RatatuiWidget};
use std::time::{Duration, Instant};

/// Progress indicator widget with multiple visualization styles
pub struct ProgressIndicatorWidget {
    /// Current progress value (0.0 to 1.0)
    progress: f32,
    /// Progress indicator style
    style: ProgressStyle,
    /// Widget title
    title: Option<String>,
    /// Show percentage text
    show_percentage: bool,
    /// Show time estimates
    show_time_estimates: bool,
    /// Session start time for time calculations
    start_time: Option<Instant>,
    /// Estimated total duration
    estimated_duration: Option<Duration>,
    /// Custom progress text
    custom_text: Option<String>,
}

/// Progress indicator visualization styles
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgressStyle {
    /// Traditional horizontal bar
    LinearBar,
    /// Minimal percentage display
    PercentageOnly,
}

impl ProgressIndicatorWidget {
    /// Create a new progress indicator
    pub fn new(style: ProgressStyle) -> Self {
        Self {
            progress: 0.0,
            style,
            title: None,
            show_percentage: true,
            show_time_estimates: false,
            start_time: None,
            estimated_duration: None,
            custom_text: None,
        }
    }

    /// Set the current progress (0.0 to 1.0)
    pub fn set_progress(&mut self, progress: f32) -> &mut Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    /// Set widget title
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = Some(title.into());
        self
    }

    /// Set whether to show percentage
    pub fn show_percentage(&mut self, show: bool) -> &mut Self {
        self.show_percentage = show;
        self
    }

    /// Set whether to show time estimates
    pub fn show_time_estimates(&mut self, show: bool) -> &mut Self {
        self.show_time_estimates = show;
        self
    }

    /// Set session start time for time calculations
    pub fn set_start_time(&mut self, start_time: Instant) -> &mut Self {
        self.start_time = Some(start_time);
        self
    }

    /// Set estimated total duration
    pub fn set_estimated_duration(&mut self, duration: Duration) -> &mut Self {
        self.estimated_duration = Some(duration);
        self
    }

    /// Set custom progress text
    pub fn custom_text(&mut self, text: impl Into<String>) -> &mut Self {
        self.custom_text = Some(text.into());
        self
    }

    /// Calculate time estimates
    fn calculate_time_estimates(&self) -> Option<(Duration, Duration)> {
        if let Some(start_time) = self.start_time {
            let elapsed = start_time.elapsed();
            if self.progress > 0.01 {
                let estimated_total =
                    Duration::from_secs_f64(elapsed.as_secs_f64() / self.progress as f64);
                let remaining = estimated_total.saturating_sub(elapsed);
                return Some((elapsed, remaining));
            }
        }
        None
    }

    /// Format duration as MM:SS
    fn format_duration(&self, duration: Duration) -> String {
        let total_seconds = duration.as_secs();
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        format!("{:02}:{:02}", minutes, seconds)
    }

    /// Create progress text
    fn create_progress_text(&self, _theme: &Theme) -> Option<String> {
        let mut parts = Vec::new();

        // Custom text takes precedence
        if let Some(custom) = &self.custom_text {
            return Some(custom.clone());
        }

        // Add percentage if enabled
        if self.show_percentage {
            parts.push(format!("{:.0}%", self.progress * 100.0));
        }

        // Add time estimates if enabled
        if self.show_time_estimates {
            if let Some((elapsed, remaining)) = self.calculate_time_estimates() {
                parts.push(format!(
                    "{} / {}",
                    self.format_duration(elapsed),
                    self.format_duration(elapsed + remaining)
                ));
            }
        }

        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" • "))
        }
    }

    /// Render linear bar progress
    fn render_linear_bar(&self, area: Rect, buf: &mut Buffer, theme: &Theme, compact: bool) {
        let progress = self.progress;

        if compact {
            // Render compact bar without border
            self.render_progress_bar(area, buf, theme, progress);
        } else {
            // Create block with optional title
            let border_state = crate::ui::theme::BorderState::Normal;
            let block = create_block(self.title.as_deref(), border_state, theme);
            let inner_area = block.inner(area);
            RatatuiWidget::render(block, area, buf);

            // Render progress bar in inner area
            self.render_progress_bar(inner_area, buf, theme, progress);
        }

        // Add progress text if there's space
        if let Some(text) = self.create_progress_text(theme) {
            let text_area = area;
            if text_area.height > 0 && text_area.width > text.len() as u16 + 2 {
                let text_x = text_area.x + (text_area.width - text.len() as u16) / 2;
                let text_y = text_area.y + text_area.height / 2;

                if text_y < text_area.y + text_area.height {
                    for (i, ch) in text.chars().enumerate() {
                        if text_x + (i as u16) < text_area.x + text_area.width {
                            buf[(text_x + i as u16, text_y)]
                                .set_char(ch)
                                .set_style(theme.typography.special.highlight);
                        }
                    }
                }
            }
        }
    }

    /// Render progress bar visualization
    fn render_progress_bar(&self, area: Rect, buf: &mut Buffer, theme: &Theme, progress: f32) {
        if area.width < 2 || area.height == 0 {
            return;
        }

        let filled_width = ((area.width as f32) * progress) as u16;

        // Render filled portion
        let filled_style = theme.components.progress_bar.filled;
        for x in 0..filled_width {
            if area.x + x < area.x + area.width {
                buf[(area.x + x, area.y)]
                    .set_symbol("█")
                    .set_style(filled_style);
            }
        }

        // Render empty portion
        let empty_style = theme.components.progress_bar.empty;
        for x in filled_width..area.width {
            if area.x + x < area.x + area.width {
                buf[(area.x + x, area.y)]
                    .set_symbol("░")
                    .set_style(empty_style);
            }
        }
    }

    /// Render percentage only
    fn render_percentage_only(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let text = if let Some(custom) = &self.custom_text {
            custom.clone()
        } else {
            format!("{:.0}%", self.progress * 100.0)
        };

        let text_len = text.len() as u16;
        if text_len <= area.width && area.height > 0 {
            let start_x = area.x + (area.width - text_len) / 2;
            let y = area.y + area.height / 2;

            for (i, ch) in text.chars().enumerate() {
                if start_x + (i as u16) < area.x + area.width && y < area.y + area.height {
                    buf[(start_x + i as u16, y)]
                        .set_char(ch)
                        .set_style(theme.typography.special.highlight);
                }
            }
        }
    }
}

impl Widget for ProgressIndicatorWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        match self.style {
            ProgressStyle::LinearBar => self.render_linear_bar(area, buf, theme, false),
            ProgressStyle::PercentageOnly => self.render_percentage_only(area, buf, theme),
        }
    }

    fn min_size(&self) -> (u16, u16) {
        match self.style {
            ProgressStyle::LinearBar => (20, 3),
            ProgressStyle::PercentageOnly => (4, 1),
        }
    }

    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        match self.style {
            ProgressStyle::LinearBar => (available.width.min(60), 3),
            ProgressStyle::PercentageOnly => (8, 1),
        }
    }
}

/// Builder for progress indicator widget
pub struct ProgressIndicatorBuilder {
    widget: ProgressIndicatorWidget,
}

impl ProgressIndicatorBuilder {
    /// Start building a progress indicator
    pub fn new(style: ProgressStyle) -> Self {
        Self {
            widget: ProgressIndicatorWidget::new(style),
        }
    }

    /// Set initial progress
    pub fn progress(mut self, progress: f32) -> Self {
        self.widget.set_progress(progress);
        self
    }

    /// Set widget title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.widget.title(title);
        self
    }

    /// Set percentage display
    pub fn show_percentage(mut self, show: bool) -> Self {
        self.widget.show_percentage(show);
        self
    }

    /// Set time estimates display
    pub fn show_time_estimates(mut self, show: bool) -> Self {
        self.widget.show_time_estimates(show);
        self
    }

    /// Set session start time
    pub fn start_time(mut self, start_time: Instant) -> Self {
        self.widget.set_start_time(start_time);
        self
    }

    /// Set custom text
    pub fn custom_text(mut self, text: impl Into<String>) -> Self {
        self.widget.custom_text(text);
        self
    }

    /// Build the widget
    pub fn build(self) -> ProgressIndicatorWidget {
        self.widget
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::Theme;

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
    fn test_progress_indicator_creation() {
        let widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        assert_eq!(widget.progress, 0.0);
        assert_eq!(widget.style, ProgressStyle::LinearBar);
        assert!(widget.show_percentage);
    }

    #[test]
    fn test_progress_setting() {
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        widget.set_progress(0.5);
        assert_eq!(widget.progress, 0.5);

        // Test clamping
        widget.set_progress(1.5);
        assert_eq!(widget.progress, 1.0);

        widget.set_progress(-0.5);
        assert_eq!(widget.progress, 0.0);
    }

    #[test]
    fn test_time_calculations() {
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        let start = Instant::now() - Duration::from_secs(30);
        widget.set_start_time(start);
        widget.set_progress(0.5);

        let estimates = widget.calculate_time_estimates();
        assert!(estimates.is_some());

        if let Some((elapsed, remaining)) = estimates {
            assert!(elapsed >= Duration::from_secs(29)); // Allow some margin
            assert!(remaining >= Duration::from_secs(29));
        }
    }

    #[test]
    fn test_duration_formatting() {
        let widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);

        assert_eq!(widget.format_duration(Duration::from_secs(65)), "01:05");
        assert_eq!(widget.format_duration(Duration::from_secs(125)), "02:05");
        assert_eq!(widget.format_duration(Duration::from_secs(3661)), "61:01");
    }

    #[test]
    fn test_builder_pattern() {
        let widget = ProgressIndicatorBuilder::new(ProgressStyle::LinearBar)
            .progress(0.75)
            .title("Test Progress")
            .show_percentage(false)
            .show_time_estimates(true)
            .custom_text("Custom")
            .build();

        assert_eq!(widget.progress, 0.75);
        assert_eq!(widget.style, ProgressStyle::LinearBar);
        assert_eq!(widget.title, Some("Test Progress".to_string()));
        assert!(!widget.show_percentage);
        assert!(widget.show_time_estimates);
        assert_eq!(widget.custom_text, Some("Custom".to_string()));
    }

    #[test]
    fn test_min_sizes() {
        let linear = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        assert_eq!(linear.min_size(), (20, 3));

        let percentage = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        assert_eq!(percentage.min_size(), (4, 1));
    }

    #[test]
    fn test_time_estimates_unavailable() {
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);

        // No start time set
        assert!(widget.calculate_time_estimates().is_none());

        // Progress too small for a meaningful estimate
        widget.set_start_time(Instant::now());
        widget.set_progress(0.0);
        assert!(widget.calculate_time_estimates().is_none());
    }

    #[test]
    fn test_progress_text_branches() {
        let theme = Theme::default();

        // Custom text takes precedence over everything else
        let mut custom = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        custom.custom_text("Loading...");
        assert_eq!(
            custom.create_progress_text(&theme),
            Some("Loading...".to_string())
        );

        // Percentage only
        let mut percentage = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        percentage.set_progress(0.25);
        assert_eq!(
            percentage.create_progress_text(&theme),
            Some("25%".to_string())
        );

        // Nothing enabled yields no text
        let mut silent = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        silent.show_percentage(false);
        assert_eq!(silent.create_progress_text(&theme), None);

        // Time estimates are appended when available
        let mut timed = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        timed.set_progress(0.5);
        timed.show_time_estimates(true);
        timed.set_start_time(Instant::now() - Duration::from_secs(30));
        let text = timed.create_progress_text(&theme).unwrap();
        assert!(text.starts_with("50%"));
        assert!(text.contains(" • "));
        assert!(text.contains('/'));
    }

    #[test]
    fn test_render_linear_bar_with_title() {
        let theme = Theme::default();
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        widget.set_progress(0.5).title("Session");

        let area = Rect::new(0, 0, 30, 3);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Session"));
        // Inner bar row is at y=1 inside the border
        let bar_row = buffer_row(&buf, 1);
        assert!(bar_row.contains('█'));
        assert!(bar_row.contains('░'));
        assert!(bar_row.contains("50%"));
    }

    #[test]
    fn test_render_linear_bar_full_and_empty() {
        let theme = Theme::default();
        let area = Rect::new(0, 0, 30, 3);

        let mut full = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        full.set_progress(1.0).show_percentage(false);
        let mut full_buf = Buffer::empty(area);
        full.render(area, &mut full_buf, &theme);
        let full_row = buffer_row(&full_buf, 1);
        assert!(full_row.contains('█'));
        assert!(!full_row.contains('░'));

        let mut empty = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        empty.set_progress(0.0).show_percentage(false);
        let mut empty_buf = Buffer::empty(area);
        empty.render(area, &mut empty_buf, &theme);
        let empty_row = buffer_row(&empty_buf, 1);
        assert!(empty_row.contains('░'));
        assert!(!empty_row.contains('█'));
    }

    #[test]
    fn test_render_linear_bar_tiny_area() {
        let theme = Theme::default();
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        widget.set_progress(0.5);

        // Too small for the inner bar or overlay text; must not panic
        let area = Rect::new(0, 0, 3, 2);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);
    }

    #[test]
    fn test_render_percentage_only() {
        let theme = Theme::default();
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        widget.set_progress(0.75);

        let area = Rect::new(0, 0, 10, 1);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "75%"));
    }

    #[test]
    fn test_render_percentage_only_custom_text() {
        let theme = Theme::default();
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        widget.custom_text("Done!");

        let area = Rect::new(0, 0, 12, 1);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Done!"));
    }

    #[test]
    fn test_render_percentage_only_text_wider_than_area() {
        let theme = Theme::default();
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        widget.custom_text("This text is far too long");

        let area = Rect::new(0, 0, 4, 1);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, &theme);

        // Text does not fit, so nothing is drawn
        assert_eq!(buffer_row(&buf, 0), "    ");
    }

    #[test]
    fn test_preferred_sizes() {
        let available = Rect::new(0, 0, 100, 20);

        let linear = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        assert_eq!(linear.preferred_size(available), (60, 3));

        let percentage = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        assert_eq!(percentage.preferred_size(available), (8, 1));
    }

    #[test]
    fn test_builder_estimated_duration() {
        let mut widget = ProgressIndicatorBuilder::new(ProgressStyle::PercentageOnly)
            .start_time(Instant::now())
            .build();
        widget.set_estimated_duration(Duration::from_secs(300));

        assert!(widget.start_time.is_some());
        assert_eq!(widget.estimated_duration, Some(Duration::from_secs(300)));
    }
}
