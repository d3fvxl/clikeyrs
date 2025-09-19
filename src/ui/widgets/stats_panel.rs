//! Statistics panel widget for displaying live performance metrics
//!
//! Provides a comprehensive dashboard for typing statistics including
//! WPM, accuracy, error rate, and session progress with visual indicators.

use crate::ui::theme::Theme;
use crate::ui::widgets::{create_block, Widget};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget as RatatuiWidget},
};
use std::time::Duration;

/// Statistics panel widget for live performance metrics
pub struct StatsPanelWidget {
    /// Current typing statistics
    stats: TypingStats,
    /// Panel layout style
    layout: PanelLayout,
    /// Widget title
    title: Option<String>,
    /// Whether to show performance indicators
    show_indicators: bool,
    /// Whether to show historical comparison
    show_comparison: bool,
    /// Historical stats for comparison
    historical_stats: Option<TypingStats>,
    /// Performance thresholds for color coding
    thresholds: PerformanceThresholds,
}

/// Typing statistics data
#[derive(Debug, Clone, Default)]
pub struct TypingStats {
    /// Words per minute (gross)
    pub wpm: f64,
    /// Words per minute (net, accounting for errors)
    pub net_wpm: f64,
    /// Accuracy percentage (0-100)
    pub accuracy: f64,
    /// Total characters typed
    pub chars_typed: usize,
    /// Number of errors made
    pub errors: usize,
    /// Session duration
    pub duration: Duration,
    /// Characters per minute
    pub chars_per_minute: f64,
    /// Error rate (errors per minute)
    pub error_rate: f64,
    /// Current streak of correct characters
    pub correct_streak: usize,
    /// Best streak in this session
    pub best_streak: usize,
}

/// Panel layout styles
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanelLayout {
    /// Compact single line layout
    Compact,
    /// Standard multi-line layout
    Standard,
    /// Detailed layout with all metrics
    Detailed,
    /// Grid layout with organized sections
    Grid,
}

/// Performance thresholds for color coding
#[derive(Debug, Clone)]
pub struct PerformanceThresholds {
    /// Good WPM threshold
    pub good_wpm: f64,
    /// Excellent WPM threshold
    pub excellent_wpm: f64,
    /// Good accuracy threshold
    pub good_accuracy: f64,
    /// Excellent accuracy threshold
    pub excellent_accuracy: f64,
}

impl Default for PerformanceThresholds {
    fn default() -> Self {
        Self {
            good_wpm: 40.0,
            excellent_wpm: 60.0,
            good_accuracy: 95.0,
            excellent_accuracy: 98.0,
        }
    }
}

impl StatsPanelWidget {
    /// Create a new statistics panel
    pub fn new(layout: PanelLayout) -> Self {
        Self {
            stats: TypingStats::default(),
            layout,
            title: None,
            show_indicators: true,
            show_comparison: false,
            historical_stats: None,
            thresholds: PerformanceThresholds::default(),
        }
    }

    /// Update the current statistics
    pub fn update_stats(&mut self, stats: TypingStats) -> &mut Self {
        self.stats = stats;
        self
    }

    /// Set widget title
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = Some(title.into());
        self
    }

    /// Set whether to show performance indicators
    pub fn show_indicators(&mut self, show: bool) -> &mut Self {
        self.show_indicators = show;
        self
    }

    /// Set whether to show historical comparison
    pub fn show_comparison(&mut self, show: bool) -> &mut Self {
        self.show_comparison = show;
        self
    }

    /// Set historical statistics for comparison
    pub fn set_historical_stats(&mut self, stats: TypingStats) -> &mut Self {
        self.historical_stats = Some(stats);
        self
    }

    /// Set performance thresholds
    pub fn set_thresholds(&mut self, thresholds: PerformanceThresholds) -> &mut Self {
        self.thresholds = thresholds;
        self
    }

    /// Get performance level for a metric
    fn get_performance_level(&self, value: f64, good_threshold: f64, excellent_threshold: f64) -> PerformanceLevel {
        if value >= excellent_threshold {
            PerformanceLevel::Excellent
        } else if value >= good_threshold {
            PerformanceLevel::Good
        } else {
            PerformanceLevel::Poor
        }
    }

    /// Get WPM performance level
    fn get_wpm_performance(&self) -> PerformanceLevel {
        self.get_performance_level(self.stats.net_wpm, self.thresholds.good_wpm, self.thresholds.excellent_wpm)
    }

    /// Get accuracy performance level
    fn get_accuracy_performance(&self) -> PerformanceLevel {
        self.get_performance_level(self.stats.accuracy, self.thresholds.good_accuracy, self.thresholds.excellent_accuracy)
    }

    /// Get style for performance level
    fn get_performance_style(&self, level: PerformanceLevel, theme: &Theme) -> Style {
        match level {
            PerformanceLevel::Excellent => theme.components.stats_panel.good_values,
            PerformanceLevel::Good => theme.components.stats_panel.values,
            PerformanceLevel::Poor => theme.components.stats_panel.poor_values,
        }
    }

    /// Create performance indicator
    fn create_indicator(&self, level: PerformanceLevel) -> &'static str {
        match level {
            PerformanceLevel::Excellent => "⭐",
            PerformanceLevel::Good => "👍",
            PerformanceLevel::Poor => "📈",
        }
    }

    /// Format duration as MM:SS
    fn format_duration(&self, duration: Duration) -> String {
        let total_seconds = duration.as_secs();
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        format!("{:02}:{:02}", minutes, seconds)
    }

    /// Create comparison text
    fn create_comparison(&self, current: f64, historical: f64, suffix: &str) -> String {
        if let Some(_) = &self.historical_stats {
            let diff = current - historical;
            let arrow = if diff > 0.0 { "↑" } else if diff < 0.0 { "↓" } else { "=" };
            format!("{:.1}{} {}{:.1}", current, suffix, arrow, diff.abs())
        } else {
            format!("{:.1}{}", current, suffix)
        }
    }

    /// Render compact layout
    fn render_compact(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 {
            return;
        }

        let mut spans = Vec::new();

        // WPM
        let wpm_perf = self.get_wpm_performance();
        let wpm_style = self.get_performance_style(wpm_perf, theme);
        spans.push(Span::styled("WPM: ", theme.components.stats_panel.labels));
        spans.push(Span::styled(format!("{:.0}", self.stats.net_wpm), wpm_style));

        // Accuracy
        spans.push(Span::styled(" • Acc: ", theme.components.stats_panel.labels));
        let acc_perf = self.get_accuracy_performance();
        let acc_style = self.get_performance_style(acc_perf, theme);
        spans.push(Span::styled(format!("{:.1}%", self.stats.accuracy), acc_style));

        // Time
        spans.push(Span::styled(" • Time: ", theme.components.stats_panel.labels));
        spans.push(Span::styled(
            self.format_duration(self.stats.duration),
            theme.components.stats_panel.values,
        ));

        // Errors
        spans.push(Span::styled(" • Errors: ", theme.components.stats_panel.labels));
        let error_style = if self.stats.errors == 0 {
            theme.components.stats_panel.good_values
        } else {
            theme.components.stats_panel.poor_values
        };
        spans.push(Span::styled(format!("{}", self.stats.errors), error_style));

        let paragraph = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);
        RatatuiWidget::render(paragraph, area, buf);
    }

    /// Render standard layout
    fn render_standard(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(area);

        if chunks.len() >= 2 {
            // First line: WPM and Accuracy
            let mut line1_spans = Vec::new();

            let wpm_perf = self.get_wpm_performance();
            let wpm_style = self.get_performance_style(wpm_perf, theme);

            if self.show_indicators {
                line1_spans.push(Span::styled(
                    self.create_indicator(wpm_perf),
                    theme.typography.special.success,
                ));
                line1_spans.push(Span::styled(" ", Style::default()));
            }

            line1_spans.push(Span::styled("WPM: ", theme.components.stats_panel.labels));
            line1_spans.push(Span::styled(format!("{:.1}", self.stats.net_wpm), wpm_style));

            line1_spans.push(Span::styled("  •  Accuracy: ", theme.components.stats_panel.labels));
            let acc_perf = self.get_accuracy_performance();
            let acc_style = self.get_performance_style(acc_perf, theme);
            line1_spans.push(Span::styled(format!("{:.1}%", self.stats.accuracy), acc_style));

            let paragraph1 = Paragraph::new(Line::from(line1_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph1, chunks[0], buf);

            // Second line: Time and Errors
            let mut line2_spans = Vec::new();
            line2_spans.push(Span::styled("Time: ", theme.components.stats_panel.labels));
            line2_spans.push(Span::styled(
                self.format_duration(self.stats.duration),
                theme.components.stats_panel.values,
            ));

            line2_spans.push(Span::styled("  •  Errors: ", theme.components.stats_panel.labels));
            let error_style = if self.stats.errors == 0 {
                theme.components.stats_panel.good_values
            } else {
                theme.components.stats_panel.poor_values
            };
            line2_spans.push(Span::styled(format!("{}", self.stats.errors), error_style));

            line2_spans.push(Span::styled("  •  Chars: ", theme.components.stats_panel.labels));
            line2_spans.push(Span::styled(
                format!("{}", self.stats.chars_typed),
                theme.components.stats_panel.values,
            ));

            let paragraph2 = Paragraph::new(Line::from(line2_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph2, chunks[1], buf);
        }
    }

    /// Render detailed layout
    fn render_detailed(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(area);

        if chunks.len() >= 4 {
            // Line 1: WPM metrics
            let mut line1_spans = Vec::new();
            let wpm_perf = self.get_wpm_performance();

            if self.show_indicators {
                line1_spans.push(Span::styled(
                    self.create_indicator(wpm_perf),
                    theme.typography.special.success,
                ));
                line1_spans.push(Span::styled(" ", Style::default()));
            }

            line1_spans.push(Span::styled("Net WPM: ", theme.components.stats_panel.labels));
            let wpm_style = self.get_performance_style(wpm_perf, theme);
            line1_spans.push(Span::styled(format!("{:.1}", self.stats.net_wpm), wpm_style));

            line1_spans.push(Span::styled("  •  Gross WPM: ", theme.components.stats_panel.labels));
            line1_spans.push(Span::styled(
                format!("{:.1}", self.stats.wpm),
                theme.components.stats_panel.values,
            ));

            let paragraph1 = Paragraph::new(Line::from(line1_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph1, chunks[0], buf);

            // Line 2: Accuracy and Error Rate
            let mut line2_spans = Vec::new();
            let acc_perf = self.get_accuracy_performance();

            line2_spans.push(Span::styled("Accuracy: ", theme.components.stats_panel.labels));
            let acc_style = self.get_performance_style(acc_perf, theme);
            line2_spans.push(Span::styled(format!("{:.1}%", self.stats.accuracy), acc_style));

            line2_spans.push(Span::styled("  •  Error Rate: ", theme.components.stats_panel.labels));
            let error_rate_style = if self.stats.error_rate < 1.0 {
                theme.components.stats_panel.good_values
            } else {
                theme.components.stats_panel.poor_values
            };
            line2_spans.push(Span::styled(format!("{:.1}/min", self.stats.error_rate), error_rate_style));

            let paragraph2 = Paragraph::new(Line::from(line2_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph2, chunks[1], buf);

            // Line 3: Characters and Time
            let mut line3_spans = Vec::new();
            line3_spans.push(Span::styled("Characters: ", theme.components.stats_panel.labels));
            line3_spans.push(Span::styled(
                format!("{}", self.stats.chars_typed),
                theme.components.stats_panel.values,
            ));

            line3_spans.push(Span::styled("  •  Time: ", theme.components.stats_panel.labels));
            line3_spans.push(Span::styled(
                self.format_duration(self.stats.duration),
                theme.components.stats_panel.values,
            ));

            let paragraph3 = Paragraph::new(Line::from(line3_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph3, chunks[2], buf);

            // Line 4: Streaks
            let mut line4_spans = Vec::new();
            line4_spans.push(Span::styled("Streak: ", theme.components.stats_panel.labels));
            line4_spans.push(Span::styled(
                format!("{}", self.stats.correct_streak),
                theme.components.stats_panel.good_values,
            ));

            line4_spans.push(Span::styled("  •  Best: ", theme.components.stats_panel.labels));
            line4_spans.push(Span::styled(
                format!("{}", self.stats.best_streak),
                theme.components.stats_panel.good_values,
            ));

            let paragraph4 = Paragraph::new(Line::from(line4_spans)).alignment(Alignment::Center);
            RatatuiWidget::render(paragraph4, chunks[3], buf);
        }
    }

    /// Render grid layout
    fn render_grid(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        if main_chunks.len() >= 2 {
            // Top half: Main metrics
            let top_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(main_chunks[0]);

            if top_chunks.len() >= 2 {
                // WPM section
                let wpm_perf = self.get_wpm_performance();
                let wpm_style = self.get_performance_style(wpm_perf, theme);
                let mut wpm_spans = Vec::new();

                if self.show_indicators {
                    wpm_spans.push(Span::styled(
                        self.create_indicator(wpm_perf),
                        theme.typography.special.success,
                    ));
                    wpm_spans.push(Span::styled(" ", Style::default()));
                }

                wpm_spans.push(Span::styled("WPM\n", theme.components.stats_panel.labels));
                wpm_spans.push(Span::styled(format!("{:.0}", self.stats.net_wpm), wpm_style));

                let wpm_paragraph = Paragraph::new(Text::from(vec![Line::from(wpm_spans)]))
                    .alignment(Alignment::Center);
                RatatuiWidget::render(wpm_paragraph, top_chunks[0], buf);

                // Accuracy section
                let acc_perf = self.get_accuracy_performance();
                let acc_style = self.get_performance_style(acc_perf, theme);
                let mut acc_spans = Vec::new();
                acc_spans.push(Span::styled("Accuracy\n", theme.components.stats_panel.labels));
                acc_spans.push(Span::styled(format!("{:.1}%", self.stats.accuracy), acc_style));

                let acc_paragraph = Paragraph::new(Text::from(vec![Line::from(acc_spans)]))
                    .alignment(Alignment::Center);
                RatatuiWidget::render(acc_paragraph, top_chunks[1], buf);
            }

            // Bottom half: Secondary metrics
            let bottom_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(main_chunks[1]);

            if bottom_chunks.len() >= 2 {
                // Errors section
                let error_style = if self.stats.errors == 0 {
                    theme.components.stats_panel.good_values
                } else {
                    theme.components.stats_panel.poor_values
                };
                let mut error_spans = Vec::new();
                error_spans.push(Span::styled("Errors\n", theme.components.stats_panel.labels));
                error_spans.push(Span::styled(format!("{}", self.stats.errors), error_style));

                let error_paragraph = Paragraph::new(Text::from(vec![Line::from(error_spans)]))
                    .alignment(Alignment::Center);
                RatatuiWidget::render(error_paragraph, bottom_chunks[0], buf);

                // Time section
                let mut time_spans = Vec::new();
                time_spans.push(Span::styled("Time\n", theme.components.stats_panel.labels));
                time_spans.push(Span::styled(
                    self.format_duration(self.stats.duration),
                    theme.components.stats_panel.values,
                ));

                let time_paragraph = Paragraph::new(Text::from(vec![Line::from(time_spans)]))
                    .alignment(Alignment::Center);
                RatatuiWidget::render(time_paragraph, bottom_chunks[1], buf);
            }
        }
    }
}

impl Widget for StatsPanelWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        // Create block if title is set
        let render_area = if let Some(title) = &self.title {
            let border_state = crate::ui::theme::BorderState::Normal;
            let block = create_block(Some(title), border_state, theme);
            let inner_area = block.inner(area);
            RatatuiWidget::render(block, area, buf);
            inner_area
        } else {
            area
        };

        // Render based on layout style
        match self.layout {
            PanelLayout::Compact => self.render_compact(render_area, buf, theme),
            PanelLayout::Standard => self.render_standard(render_area, buf, theme),
            PanelLayout::Detailed => self.render_detailed(render_area, buf, theme),
            PanelLayout::Grid => self.render_grid(render_area, buf, theme),
        }
    }

    fn min_size(&self) -> (u16, u16) {
        match self.layout {
            PanelLayout::Compact => (30, 1),
            PanelLayout::Standard => (40, 2),
            PanelLayout::Detailed => (50, 4),
            PanelLayout::Grid => (20, 4),
        }
    }

    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        match self.layout {
            PanelLayout::Compact => (available.width.min(80), 1),
            PanelLayout::Standard => (available.width.min(80), 2),
            PanelLayout::Detailed => (available.width.min(80), 4),
            PanelLayout::Grid => (available.width.min(40), 4),
        }
    }
}

/// Performance levels for color coding
#[derive(Debug, Clone, Copy, PartialEq)]
enum PerformanceLevel {
    Excellent,
    Good,
    Poor,
}

/// Builder for statistics panel widget
pub struct StatsPanelBuilder {
    widget: StatsPanelWidget,
}

impl StatsPanelBuilder {
    /// Start building a statistics panel
    pub fn new(layout: PanelLayout) -> Self {
        Self {
            widget: StatsPanelWidget::new(layout),
        }
    }

    /// Set initial statistics
    pub fn stats(mut self, stats: TypingStats) -> Self {
        self.widget.update_stats(stats);
        self
    }

    /// Set widget title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.widget.title(title);
        self
    }

    /// Set performance indicators
    pub fn show_indicators(mut self, show: bool) -> Self {
        self.widget.show_indicators(show);
        self
    }

    /// Set historical comparison
    pub fn show_comparison(mut self, show: bool) -> Self {
        self.widget.show_comparison(show);
        self
    }

    /// Set historical stats
    pub fn historical_stats(mut self, stats: TypingStats) -> Self {
        self.widget.set_historical_stats(stats);
        self
    }

    /// Set performance thresholds
    pub fn thresholds(mut self, thresholds: PerformanceThresholds) -> Self {
        self.widget.set_thresholds(thresholds);
        self
    }

    /// Build the widget
    pub fn build(self) -> StatsPanelWidget {
        self.widget
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::Theme;

    #[test]
    fn test_stats_panel_creation() {
        let widget = StatsPanelWidget::new(PanelLayout::Standard);
        assert_eq!(widget.layout, PanelLayout::Standard);
        assert!(widget.show_indicators);
    }

    #[test]
    fn test_performance_levels() {
        let widget = StatsPanelWidget::new(PanelLayout::Standard);
        let mut stats = TypingStats::default();

        // Test excellent performance
        stats.net_wpm = 65.0;
        stats.accuracy = 99.0;
        let mut widget = widget;
        widget.update_stats(stats.clone());

        assert_eq!(widget.get_wpm_performance(), PerformanceLevel::Excellent);
        assert_eq!(widget.get_accuracy_performance(), PerformanceLevel::Excellent);

        // Test poor performance
        stats.net_wpm = 20.0;
        stats.accuracy = 85.0;
        widget.update_stats(stats);

        assert_eq!(widget.get_wpm_performance(), PerformanceLevel::Poor);
        assert_eq!(widget.get_accuracy_performance(), PerformanceLevel::Poor);
    }

    #[test]
    fn test_duration_formatting() {
        let widget = StatsPanelWidget::new(PanelLayout::Standard);

        assert_eq!(widget.format_duration(Duration::from_secs(65)), "01:05");
        assert_eq!(widget.format_duration(Duration::from_secs(125)), "02:05");
        assert_eq!(widget.format_duration(Duration::from_secs(3661)), "61:01");
    }

    #[test]
    fn test_min_sizes() {
        let compact = StatsPanelWidget::new(PanelLayout::Compact);
        assert_eq!(compact.min_size(), (30, 1));

        let standard = StatsPanelWidget::new(PanelLayout::Standard);
        assert_eq!(standard.min_size(), (40, 2));

        let detailed = StatsPanelWidget::new(PanelLayout::Detailed);
        assert_eq!(detailed.min_size(), (50, 4));

        let grid = StatsPanelWidget::new(PanelLayout::Grid);
        assert_eq!(grid.min_size(), (20, 4));
    }

    #[test]
    fn test_builder_pattern() {
        let stats = TypingStats {
            wpm: 45.0,
            net_wpm: 42.0,
            accuracy: 96.0,
            chars_typed: 100,
            errors: 4,
            duration: Duration::from_secs(120),
            chars_per_minute: 210.0,
            error_rate: 2.0,
            correct_streak: 15,
            best_streak: 25,
        };

        let widget = StatsPanelBuilder::new(PanelLayout::Detailed)
            .stats(stats.clone())
            .title("Performance")
            .show_indicators(true)
            .show_comparison(true)
            .build();

        assert_eq!(widget.layout, PanelLayout::Detailed);
        assert_eq!(widget.stats.wpm, 45.0);
        assert_eq!(widget.title, Some("Performance".to_string()));
        assert!(widget.show_indicators);
        assert!(widget.show_comparison);
    }

    #[test]
    fn test_performance_thresholds() {
        let mut thresholds = PerformanceThresholds::default();
        thresholds.good_wpm = 50.0;
        thresholds.excellent_wpm = 70.0;

        let mut widget = StatsPanelWidget::new(PanelLayout::Standard);
        widget.set_thresholds(thresholds.clone());

        assert_eq!(widget.thresholds.good_wpm, 50.0);
        assert_eq!(widget.thresholds.excellent_wpm, 70.0);
    }
}
