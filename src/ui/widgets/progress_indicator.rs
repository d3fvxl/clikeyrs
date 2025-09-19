//! Progress indicator widget for visual progress feedback
//!
//! Provides various styles of progress indicators including linear bars,
//! circular indicators, and text-based progress visualization.

use crate::ui::theme::Theme;
use crate::ui::widgets::{create_block, Widget};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, Paragraph, Widget as RatatuiWidget},
};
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
    /// Animation state for smooth transitions
    animation_progress: f32,
    /// Whether animations are enabled
    enable_animations: bool,
}

/// Progress indicator visualization styles
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgressStyle {
    /// Traditional horizontal bar
    LinearBar,
    /// Compact linear bar without border
    LinearBarCompact,
    /// Circular progress indicator
    Circular,
    /// Text-based progress with blocks
    TextBlocks,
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
            animation_progress: 0.0,
            enable_animations: true,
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

    /// Enable or disable animations
    pub fn enable_animations(&mut self, enable: bool) -> &mut Self {
        self.enable_animations = enable;
        self
    }

    /// Update animation state
    pub fn update_animation(&mut self, delta_time: Duration) {
        if self.enable_animations {
            let target = self.progress;
            let speed = 5.0; // Animation speed
            let delta_seconds = delta_time.as_secs_f32();

            if (self.animation_progress - target).abs() > 0.001 {
                let direction = if target > self.animation_progress { 1.0 } else { -1.0 };
                let change = speed * delta_seconds * direction;
                self.animation_progress += change;
                self.animation_progress = self.animation_progress.clamp(0.0, 1.0);

                // Snap to target if close enough
                if (self.animation_progress - target).abs() < 0.01 {
                    self.animation_progress = target;
                }
            }
        } else {
            self.animation_progress = self.progress;
        }
    }

    /// Get display progress (animated or direct)
    fn display_progress(&self) -> f32 {
        if self.enable_animations {
            self.animation_progress
        } else {
            self.progress
        }
    }

    /// Calculate time estimates
    fn calculate_time_estimates(&self) -> Option<(Duration, Duration)> {
        if let Some(start_time) = self.start_time {
            let elapsed = start_time.elapsed();
            if self.progress > 0.01 {
                let estimated_total = Duration::from_secs_f64(
                    elapsed.as_secs_f64() / self.progress as f64
                );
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
    fn create_progress_text(&self, theme: &Theme) -> Option<String> {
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
        let progress = self.display_progress();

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
            let text_area = if compact { area } else { area };
            if text_area.height > 0 && text_area.width > text.len() as u16 + 2 {
                let text_x = text_area.x + (text_area.width - text.len() as u16) / 2;
                let text_y = text_area.y + text_area.height / 2;

                if text_y < text_area.y + text_area.height {
                    for (i, ch) in text.chars().enumerate() {
                        if text_x + (i as u16) < text_area.x + text_area.width {
                            buf.get_mut(text_x + i as u16, text_y)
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
        let empty_width = area.width - filled_width;

        // Render filled portion
        let filled_style = theme.components.progress_bar.filled;
        for x in 0..filled_width {
            if area.x + x < area.x + area.width {
                buf.get_mut(area.x + x, area.y)
                    .set_symbol("█")
                    .set_style(filled_style);
            }
        }

        // Render empty portion
        let empty_style = theme.components.progress_bar.empty;
        for x in filled_width..area.width {
            if area.x + x < area.x + area.width {
                buf.get_mut(area.x + x, area.y)
                    .set_symbol("░")
                    .set_style(empty_style);
            }
        }
    }

    /// Render circular progress indicator
    fn render_circular(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let progress = self.display_progress();
        let center_x = area.x + area.width / 2;
        let center_y = area.y + area.height / 2;

        // Simple circular representation using characters
        let radius = (area.width.min(area.height) / 2).saturating_sub(1);
        if radius == 0 {
            return;
        }

        // Draw circle outline
        let outline_style = theme.components.progress_bar.border;
        let steps = 8; // 8-step circle approximation
        let filled_steps = ((progress * steps as f32).round() as usize).min(steps);

        let circle_chars = ['◜', '◝', '◞', '◟', '◜', '◝', '◞', '◟'];
        let filled_chars = ['◐', '◓', '◑', '◒', '◐', '◓', '◑', '◒'];

        for i in 0..steps {
            let angle = (i as f32 / steps as f32) * 2.0 * std::f32::consts::PI;
            let x = center_x as f32 + (radius as f32 * angle.cos()).round();
            let y = center_y as f32 + (radius as f32 * angle.sin()).round();

            if x >= area.x as f32 && x < (area.x + area.width) as f32 &&
               y >= area.y as f32 && y < (area.y + area.height) as f32 {
                let ch = if i < filled_steps {
                    filled_chars[i % filled_chars.len()]
                } else {
                    circle_chars[i % circle_chars.len()]
                };

                let style = if i < filled_steps {
                    theme.components.progress_bar.filled
                } else {
                    theme.components.progress_bar.empty
                };

                buf.get_mut(x as u16, y as u16)
                    .set_char(ch)
                    .set_style(style);
            }
        }

        // Add percentage in center if there's space
        if self.show_percentage && radius >= 2 {
            let percentage_text = format!("{:.0}%", progress * 100.0);
            let text_len = percentage_text.len() as u16;
            if text_len <= area.width && center_y >= area.y && center_y < area.y + area.height {
                let start_x = center_x.saturating_sub(text_len / 2);
                for (i, ch) in percentage_text.chars().enumerate() {
                    let x = start_x + i as u16;
                    if x >= area.x && x < area.x + area.width {
                        buf.get_mut(x, center_y)
                            .set_char(ch)
                            .set_style(theme.typography.special.highlight);
                    }
                }
            }
        }
    }

    /// Render text blocks progress
    fn render_text_blocks(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let progress = self.display_progress();

        if area.width < 10 || area.height == 0 {
            return;
        }

        let blocks = 10; // Number of blocks to display
        let filled_blocks = ((progress * blocks as f32).round() as usize).min(blocks);

        let block_width = area.width / blocks as u16;
        let remaining_width = area.width % blocks as u16;

        for i in 0..blocks {
            let block_x = area.x + (i as u16 * block_width) + if (i as u16) < remaining_width { i as u16 } else { remaining_width };
            let block_w = block_width + if (i as u16) < remaining_width { 1 } else { 0 };

            if block_x + block_w <= area.x + area.width {
                let style = if i < filled_blocks {
                    theme.components.progress_bar.filled
                } else {
                    theme.components.progress_bar.empty
                };

                let symbol = if i < filled_blocks { "█" } else { "░" };

                for x in 0..block_w {
                    if block_x + x < area.x + area.width {
                        buf.get_mut(block_x + x, area.y)
                            .set_symbol(symbol)
                            .set_style(style);
                    }
                }
            }
        }

        // Add text below if there's space
        if area.height > 1 {
            if let Some(text) = self.create_progress_text(theme) {
                let text_y = area.y + 1;
                let text_x = area.x + (area.width.saturating_sub(text.len() as u16)) / 2;

                for (i, ch) in text.chars().enumerate() {
                    if text_x + (i as u16) < area.x + area.width && text_y < area.y + area.height {
                        buf.get_mut(text_x + i as u16, text_y)
                            .set_char(ch)
                            .set_style(theme.typography.default);
                    }
                }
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
                    buf.get_mut(start_x + i as u16, y)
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
            ProgressStyle::LinearBarCompact => self.render_linear_bar(area, buf, theme, true),
            ProgressStyle::Circular => self.render_circular(area, buf, theme),
            ProgressStyle::TextBlocks => self.render_text_blocks(area, buf, theme),
            ProgressStyle::PercentageOnly => self.render_percentage_only(area, buf, theme),
        }
    }

    fn min_size(&self) -> (u16, u16) {
        match self.style {
            ProgressStyle::LinearBar => (20, 3),
            ProgressStyle::LinearBarCompact => (10, 1),
            ProgressStyle::Circular => (5, 3),
            ProgressStyle::TextBlocks => (10, 2),
            ProgressStyle::PercentageOnly => (4, 1),
        }
    }

    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        match self.style {
            ProgressStyle::LinearBar => (available.width.min(60), 3),
            ProgressStyle::LinearBarCompact => (available.width, 1),
            ProgressStyle::Circular => {
                let size = available.width.min(available.height).min(10);
                (size, size)
            }
            ProgressStyle::TextBlocks => (available.width.min(40), 2),
            ProgressStyle::PercentageOnly => (8, 1),
        }
    }

    fn update(&mut self) {
        // Update animations if needed
        if self.enable_animations {
            let delta = Duration::from_millis(16); // 60 FPS
            self.update_animation(delta);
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

    /// Set animation enabled
    pub fn animations(mut self, enable: bool) -> Self {
        self.widget.enable_animations(enable);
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
        let widget = ProgressIndicatorBuilder::new(ProgressStyle::Circular)
            .progress(0.75)
            .title("Test Progress")
            .show_percentage(false)
            .show_time_estimates(true)
            .custom_text("Custom")
            .animations(false)
            .build();

        assert_eq!(widget.progress, 0.75);
        assert_eq!(widget.style, ProgressStyle::Circular);
        assert_eq!(widget.title, Some("Test Progress".to_string()));
        assert!(!widget.show_percentage);
        assert!(widget.show_time_estimates);
        assert_eq!(widget.custom_text, Some("Custom".to_string()));
        assert!(!widget.enable_animations);
    }

    #[test]
    fn test_min_sizes() {
        let linear = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        assert_eq!(linear.min_size(), (20, 3));

        let compact = ProgressIndicatorWidget::new(ProgressStyle::LinearBarCompact);
        assert_eq!(compact.min_size(), (10, 1));

        let circular = ProgressIndicatorWidget::new(ProgressStyle::Circular);
        assert_eq!(circular.min_size(), (5, 3));

        let percentage = ProgressIndicatorWidget::new(ProgressStyle::PercentageOnly);
        assert_eq!(percentage.min_size(), (4, 1));
    }

    #[test]
    fn test_animation_updates() {
        let mut widget = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
        widget.enable_animations(true);
        widget.set_progress(1.0);

        assert_eq!(widget.animation_progress, 0.0);

        // Simulate animation update
        widget.update_animation(Duration::from_millis(100));
        assert!(widget.animation_progress > 0.0);
        assert!(widget.animation_progress < 1.0);
    }
}
