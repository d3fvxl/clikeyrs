//! Modern renderer for terminal UI components
//!
//! Provides high-level rendering abstractions and utilities for
//! consistent visual presentation across all UI components.

use crate::ui::theme::Theme;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Widget as RatatuiWidget},
};

/// Modern renderer for terminal UI components
#[derive(Debug)]
pub struct ModernRenderer {
    /// Whether animations are enabled
    animations_enabled: bool,
    /// Current frame time for animations
    frame_time: std::time::Instant,
    /// Performance tracking
    render_stats: RenderStats,
}

/// Rendering statistics for performance monitoring
#[derive(Debug, Clone, Default)]
pub struct RenderStats {
    /// Total frames rendered
    pub frames_rendered: u64,
    /// Average frame time
    pub avg_frame_time: std::time::Duration,
    /// Last frame time
    pub last_frame_time: std::time::Duration,
    /// Total render time
    pub total_render_time: std::time::Duration,
}

/// Rendering context for theme-aware rendering
pub struct RenderContext<'a> {
    /// Current theme
    pub theme: &'a Theme,
    /// Target buffer
    pub buffer: &'a mut Buffer,
    /// Rendering area
    pub area: Rect,
    /// Frame timestamp
    pub frame_time: std::time::Instant,
}

/// Animation state for smooth transitions
#[derive(Debug, Clone)]
pub struct AnimationState {
    /// Animation progress (0.0 to 1.0)
    pub progress: f32,
    /// Animation duration
    pub duration: std::time::Duration,
    /// Animation start time
    pub start_time: std::time::Instant,
    /// Whether animation is complete
    pub complete: bool,
}

impl ModernRenderer {
    /// Create a new modern renderer
    pub fn new() -> Self {
        Self {
            animations_enabled: true,
            frame_time: std::time::Instant::now(),
            render_stats: RenderStats::default(),
        }
    }

    /// Enable or disable animations
    pub fn set_animations_enabled(&mut self, enabled: bool) {
        self.animations_enabled = enabled;
    }

    /// Update frame time for animations
    pub fn update_frame_time(&mut self) {
        let now = std::time::Instant::now();
        let frame_duration = now - self.frame_time;

        self.render_stats.last_frame_time = frame_duration;
        self.render_stats.total_render_time += frame_duration;
        self.render_stats.frames_rendered += 1;

        // Calculate rolling average
        if self.render_stats.frames_rendered > 0 {
            self.render_stats.avg_frame_time =
                self.render_stats.total_render_time / self.render_stats.frames_rendered as u32;
        }

        self.frame_time = now;
    }

    /// Get current render statistics
    pub fn stats(&self) -> &RenderStats {
        &self.render_stats
    }

    /// Reset render statistics
    pub fn reset_stats(&mut self) {
        self.render_stats = RenderStats::default();
    }

    /// Render a styled block with theme awareness
    pub fn render_themed_block(
        &self,
        ctx: &mut RenderContext,
        title: Option<&str>,
        border_style: BorderStyle,
    ) -> Rect {
        let border_color = match border_style {
            BorderStyle::Normal => ctx.theme.components.borders.default,
            BorderStyle::Focused => ctx.theme.components.borders.focused,
            BorderStyle::Success => ctx.theme.components.borders.success,
            BorderStyle::Error => ctx.theme.components.borders.error,
        };

        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(border_color);

        if let Some(title_text) = title {
            block = block.title(title_text);
        }

        let inner_area = block.inner(ctx.area);
        RatatuiWidget::render(block, ctx.area, ctx.buffer);
        inner_area
    }

    /// Render centered text with theme styling
    pub fn render_centered_text(
        &self,
        ctx: &mut RenderContext,
        text: &str,
        style_type: TextStyleType,
    ) {
        let style = self.get_text_style(ctx.theme, style_type);
        let paragraph = Paragraph::new(text)
            .style(style)
            .alignment(ratatui::layout::Alignment::Center);

        RatatuiWidget::render(paragraph, ctx.area, ctx.buffer);
    }

    /// Render multi-line text with word wrapping
    pub fn render_wrapped_text(
        &self,
        ctx: &mut RenderContext,
        text: &str,
        style_type: TextStyleType,
    ) {
        let style = self.get_text_style(ctx.theme, style_type);
        let paragraph = Paragraph::new(text)
            .style(style)
            .wrap(ratatui::widgets::Wrap { trim: true });

        RatatuiWidget::render(paragraph, ctx.area, ctx.buffer);
    }

    /// Render a progress bar with animation support
    pub fn render_progress_bar(
        &self,
        ctx: &mut RenderContext,
        progress: f32,
        animation: Option<&AnimationState>,
    ) {
        let display_progress = if let Some(anim) = animation {
            if self.animations_enabled && !anim.complete {
                progress * anim.progress
            } else {
                progress
            }
        } else {
            progress
        };

        let filled_width = (ctx.area.width as f32 * display_progress.clamp(0.0, 1.0)) as u16;
        let _empty_width = ctx.area.width.saturating_sub(filled_width);

        // Render filled portion
        for x in 0..filled_width {
            if ctx.area.x + x < ctx.area.x + ctx.area.width {
                ctx.buffer.get_mut(ctx.area.x + x, ctx.area.y)
                    .set_symbol("█")
                    .set_style(ctx.theme.components.progress_bar.filled);
            }
        }

        // Render empty portion
        for x in filled_width..ctx.area.width {
            if ctx.area.x + x < ctx.area.x + ctx.area.width {
                ctx.buffer.get_mut(ctx.area.x + x, ctx.area.y)
                    .set_symbol("░")
                    .set_style(ctx.theme.components.progress_bar.empty);
            }
        }
    }

    /// Render a modal overlay
    pub fn render_modal_overlay(
        &self,
        ctx: &mut RenderContext,
        content_area: Rect,
    ) {
        // Clear the content area
        RatatuiWidget::render(Clear, content_area, ctx.buffer);

        // Add semi-transparent overlay effect (simplified)
        for y in content_area.y..content_area.y + content_area.height {
            for x in content_area.x..content_area.x + content_area.width {
                let cell = ctx.buffer.get_mut(x, y);
                cell.set_bg(Color::Black);
                cell.set_style(cell.style().add_modifier(Modifier::DIM));
            }
        }
    }

    /// Render typing feedback with different character states
    pub fn render_typing_feedback(
        &self,
        ctx: &mut RenderContext,
        content: &str,
        cursor_position: usize,
        errors: &[usize],
    ) {
        let chars: Vec<char> = content.chars().collect();
        let mut lines = Vec::new();
        let mut current_line = Vec::new();

        for (i, &ch) in chars.iter().enumerate() {
            let style = if errors.contains(&i) {
                ctx.theme.typography.code.error
            } else if i < cursor_position {
                ctx.theme.typography.code.correct
            } else if i == cursor_position {
                ctx.theme.typography.code.cursor
            } else {
                ctx.theme.typography.code.pending
            };

            if ch == '\n' {
                lines.push(Line::from(current_line.clone()));
                current_line.clear();
            } else {
                current_line.push(Span::styled(ch.to_string(), style));
            }
        }

        if !current_line.is_empty() {
            lines.push(Line::from(current_line));
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .alignment(ratatui::layout::Alignment::Left);

        RatatuiWidget::render(paragraph, ctx.area, ctx.buffer);
    }

    /// Render statistics grid
    pub fn render_stats_grid(
        &self,
        ctx: &mut RenderContext,
        stats: &[StatItem],
        columns: usize,
    ) {
        if stats.is_empty() || columns == 0 {
            return;
        }

        let rows = (stats.len() + columns - 1) / columns;
        let cell_width = ctx.area.width / columns as u16;
        let cell_height = if rows > 0 { ctx.area.height / rows as u16 } else { 1 };

        for (i, stat) in stats.iter().enumerate() {
            let col = i % columns;
            let row = i / columns;

            if row >= rows {
                break;
            }

            let cell_area = Rect {
                x: ctx.area.x + (col as u16 * cell_width),
                y: ctx.area.y + (row as u16 * cell_height),
                width: cell_width,
                height: cell_height,
            };

            self.render_stat_item(ctx, cell_area, stat);
        }
    }

    /// Render individual stat item
    fn render_stat_item(
        &self,
        ctx: &mut RenderContext,
        area: Rect,
        stat: &StatItem,
    ) {
        if area.height < 2 {
            return;
        }

        // Label
        let label_area = Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: 1,
        };

        let label_paragraph = Paragraph::new(stat.label.as_str())
            .style(ctx.theme.components.stats_panel.labels)
            .alignment(ratatui::layout::Alignment::Center);
        RatatuiWidget::render(label_paragraph, label_area, ctx.buffer);

        // Value
        let value_area = Rect {
            x: area.x,
            y: area.y + 1,
            width: area.width,
            height: area.height - 1,
        };

        let value_style = match stat.performance {
            StatPerformance::Good => ctx.theme.components.stats_panel.good_values,
            StatPerformance::Poor => ctx.theme.components.stats_panel.poor_values,
            StatPerformance::Normal => ctx.theme.components.stats_panel.values,
        };

        let value_paragraph = Paragraph::new(stat.value.as_str())
            .style(value_style)
            .alignment(ratatui::layout::Alignment::Center);
        RatatuiWidget::render(value_paragraph, value_area, ctx.buffer);
    }

    /// Get text style based on type and theme
    fn get_text_style(&self, theme: &Theme, style_type: TextStyleType) -> Style {
        match style_type {
            TextStyleType::Title => theme.typography.headings.title,
            TextStyleType::Normal => theme.typography.default,
            TextStyleType::Success => theme.typography.special.success,
            TextStyleType::Error => theme.typography.special.error,
            TextStyleType::Warning => theme.typography.special.warning,
            TextStyleType::Info => theme.typography.special.info,
            TextStyleType::Subtle => theme.typography.special.subtle,
            TextStyleType::Highlight => theme.typography.special.highlight,
        }
    }
}

impl Default for ModernRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Border styling options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BorderStyle {
    Normal,
    Focused,
    Success,
    Error,
}

/// Text styling types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextStyleType {
    Title,
    Normal,
    Success,
    Error,
    Warning,
    Info,
    Subtle,
    Highlight,
}

/// Statistics item for grid rendering
#[derive(Debug, Clone)]
pub struct StatItem {
    pub label: String,
    pub value: String,
    pub performance: StatPerformance,
}

/// Performance indicator for statistics
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatPerformance {
    Good,
    Normal,
    Poor,
}

impl StatItem {
    /// Create a new stat item
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            performance: StatPerformance::Normal,
        }
    }

    /// Set performance level
    pub fn with_performance(mut self, performance: StatPerformance) -> Self {
        self.performance = performance;
        self
    }
}

impl AnimationState {
    /// Create a new animation state
    pub fn new(duration: std::time::Duration) -> Self {
        Self {
            progress: 0.0,
            duration,
            start_time: std::time::Instant::now(),
            complete: false,
        }
    }

    /// Update animation progress
    pub fn update(&mut self) {
        let elapsed = self.start_time.elapsed();
        if elapsed >= self.duration {
            self.progress = 1.0;
            self.complete = true;
        } else {
            self.progress = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        }
    }

    /// Reset animation
    pub fn reset(&mut self) {
        self.progress = 0.0;
        self.start_time = std::time::Instant::now();
        self.complete = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_renderer_creation() {
        let renderer = ModernRenderer::new();
        assert!(renderer.animations_enabled);
        assert_eq!(renderer.render_stats.frames_rendered, 0);
    }

    #[test]
    fn test_animation_state() {
        let mut anim = AnimationState::new(std::time::Duration::from_millis(100));
        assert_eq!(anim.progress, 0.0);
        assert!(!anim.complete);

        // Simulate time passing
        std::thread::sleep(std::time::Duration::from_millis(50));
        anim.update();
        assert!(anim.progress > 0.0);
        assert!(anim.progress < 1.0);
        assert!(!anim.complete);

        // Complete animation
        std::thread::sleep(std::time::Duration::from_millis(60));
        anim.update();
        assert_eq!(anim.progress, 1.0);
        assert!(anim.complete);
    }

    #[test]
    fn test_stat_item_creation() {
        let item = StatItem::new("WPM", "45")
            .with_performance(StatPerformance::Good);

        assert_eq!(item.label, "WPM");
        assert_eq!(item.value, "45");
        assert_eq!(item.performance, StatPerformance::Good);
    }

    #[test]
    fn test_render_stats_tracking() {
        let mut renderer = ModernRenderer::new();

        // Simulate frame updates
        renderer.update_frame_time();
        std::thread::sleep(std::time::Duration::from_millis(1));
        renderer.update_frame_time();

        let stats = renderer.stats();
        assert_eq!(stats.frames_rendered, 2);
        assert!(stats.last_frame_time > std::time::Duration::ZERO);
    }

    #[test]
    fn test_animations_toggle() {
        let mut renderer = ModernRenderer::new();
        assert!(renderer.animations_enabled);

        renderer.set_animations_enabled(false);
        assert!(!renderer.animations_enabled);
    }
}
