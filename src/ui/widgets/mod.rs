//! Modern widget system for the terminal UI
//!
//! Provides reusable UI components built on top of ratatui for consistent
//! and maintainable user interface elements. Each widget follows the
//! single responsibility principle and can be easily composed.

use crate::ui::theme::{BorderState, Theme};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Widget as RatatuiWidget},
};

// Constants for layout calculations
const TITLE_BAR_HEIGHT: u16 = 3;
const STATUS_BAR_HEIGHT: u16 = 3;
const MIN_CONTENT_WIDTH: u16 = 20;
const MIN_CONTENT_HEIGHT: u16 = 5;

pub mod code_display;
pub mod message_box;
pub mod progress_indicator;
pub mod stats_panel;

pub use code_display::CodeDisplayWidget;
pub use message_box::MessageBoxWidget;
pub use progress_indicator::ProgressIndicatorWidget;
pub use stats_panel::StatsPanelWidget;

/// Base trait for all widgets
pub trait Widget {
    /// Render the widget to the given area
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme);

    /// Get the minimum size required for this widget
    fn min_size(&self) -> (u16, u16) {
        (MIN_CONTENT_WIDTH, MIN_CONTENT_HEIGHT)
    }

    /// Get the preferred size for this widget
    fn preferred_size(&self, available: Rect) -> (u16, u16) {
        (available.width, available.height)
    }

    /// Handle input events (return true if handled)
    fn handle_event(&mut self, _event: &crossterm::event::Event) -> bool {
        false
    }

    /// Update widget state
    fn update(&mut self) {}
}

/// Container widget for layout management
pub struct ContainerWidget {
    /// Child widgets
    children: Vec<Box<dyn Widget>>,
    /// Layout direction
    direction: Direction,
    /// Layout constraints
    constraints: Vec<Constraint>,
    /// Margin around the container
    margin: Margin,
}

impl ContainerWidget {
    /// Create a new container widget
    pub fn new(direction: Direction) -> Self {
        Self {
            children: Vec::new(),
            direction,
            constraints: Vec::new(),
            margin: Margin {
                vertical: 0,
                horizontal: 0,
            },
        }
    }

    /// Add a child widget
    pub fn add_child(mut self, widget: Box<dyn Widget>, constraint: Constraint) -> Self {
        self.children.push(widget);
        self.constraints.push(constraint);
        self
    }

    /// Set margin
    pub fn margin(mut self, margin: Margin) -> Self {
        self.margin = margin;
        self
    }
}

impl Widget for ContainerWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if self.children.is_empty() {
            return;
        }

        let area = area.inner(self.margin);
        let chunks = Layout::default()
            .direction(self.direction)
            .constraints(self.constraints.clone())
            .split(area);

        for (i, child) in self.children.iter_mut().enumerate() {
            if i < chunks.len() {
                child.render(chunks[i], buf, theme);
            }
        }
    }
}

/// Title bar widget
pub struct TitleBarWidget {
    /// Title text
    title: String,
    /// Subtitle text (optional)
    subtitle: Option<String>,
    /// Show application icon
    show_icon: bool,
    /// Center the title
    center: bool,
}

impl TitleBarWidget {
    /// Create a new title bar
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            show_icon: true,
            center: true,
        }
    }

    /// Set subtitle
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set whether to show icon
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    /// Set whether to center the title
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }
}

impl Widget for TitleBarWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let mut spans = Vec::new();

        // Add icon
        if self.show_icon {
            spans.push(Span::styled("⌨️  ", theme.typography.headings.title));
        }

        // Add main title
        spans.push(Span::styled(&self.title, theme.typography.headings.title));

        // Add subtitle if present
        if let Some(subtitle) = &self.subtitle {
            spans.push(Span::styled(
                format!(" - {}", subtitle),
                theme.typography.special.subtle,
            ));
        }

        let paragraph = Paragraph::new(Line::from(spans))
            .alignment(if self.center {
                Alignment::Center
            } else {
                Alignment::Left
            })
            .block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(theme.components.borders.default),
            );

        RatatuiWidget::render(paragraph, area, buf);
    }

    fn min_size(&self) -> (u16, u16) {
        let icon_width = if self.show_icon { 3 } else { 0 };
        let subtitle_width = self.subtitle.as_ref().map_or(0, |s| s.len() as u16 + 3);
        let total_width = self.title.len() as u16 + icon_width + subtitle_width;
        (total_width.max(MIN_CONTENT_WIDTH), TITLE_BAR_HEIGHT)
    }
}

/// Status bar widget for bottom information
pub struct StatusBarWidget {
    /// Left-aligned items
    left_items: Vec<StatusItem>,
    /// Center-aligned items
    center_items: Vec<StatusItem>,
    /// Right-aligned items
    right_items: Vec<StatusItem>,
}

impl StatusBarWidget {
    /// Create a new status bar
    pub fn new() -> Self {
        Self {
            left_items: Vec::new(),
            center_items: Vec::new(),
            right_items: Vec::new(),
        }
    }

    /// Add item to the left section
    pub fn add_left(mut self, item: StatusItem) -> Self {
        self.left_items.push(item);
        self
    }

    /// Add item to the center section
    pub fn add_center(mut self, item: StatusItem) -> Self {
        self.center_items.push(item);
        self
    }

    /// Add item to the right section
    pub fn add_right(mut self, item: StatusItem) -> Self {
        self.right_items.push(item);
        self
    }
}

impl Widget for StatusBarWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(33),
                Constraint::Percentage(34),
                Constraint::Percentage(33),
            ])
            .split(area);

        // Render left items
        if !self.left_items.is_empty() {
            let left_spans: Vec<Span> = self
                .left_items
                .iter()
                .flat_map(|item| item.to_spans(theme))
                .collect();
            let paragraph = Paragraph::new(Line::from(left_spans))
                .alignment(Alignment::Left)
                .block(
                    Block::default()
                        .borders(Borders::TOP)
                        .border_style(theme.components.borders.default),
                );
            RatatuiWidget::render(paragraph, chunks[0], buf);
        }

        // Render center items
        if !self.center_items.is_empty() {
            let center_spans: Vec<Span> = self
                .center_items
                .iter()
                .flat_map(|item| item.to_spans(theme))
                .collect();
            let paragraph = Paragraph::new(Line::from(center_spans))
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::TOP)
                        .border_style(theme.components.borders.default),
                );
            RatatuiWidget::render(paragraph, chunks[1], buf);
        }

        // Render right items
        if !self.right_items.is_empty() {
            let right_spans: Vec<Span> = self
                .right_items
                .iter()
                .flat_map(|item| item.to_spans(theme))
                .collect();
            let paragraph = Paragraph::new(Line::from(right_spans))
                .alignment(Alignment::Right)
                .block(
                    Block::default()
                        .borders(Borders::TOP)
                        .border_style(theme.components.borders.default),
                );
            RatatuiWidget::render(paragraph, chunks[2], buf);
        }
    }

    fn min_size(&self) -> (u16, u16) {
        (MIN_CONTENT_WIDTH * 2, STATUS_BAR_HEIGHT)
    }
}

impl Default for StatusBarWidget {
    fn default() -> Self {
        Self::new()
    }
}

/// Status bar item
pub struct StatusItem {
    /// Item label
    pub label: String,
    /// Item value
    pub value: String,
    /// Item style type
    pub style_type: StatusItemType,
}

impl StatusItem {
    /// Create a new status item
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            style_type: StatusItemType::Normal,
        }
    }

    /// Set the style type
    pub fn style(mut self, style_type: StatusItemType) -> Self {
        self.style_type = style_type;
        self
    }

    /// Convert to spans for rendering
    pub fn to_spans(&self, theme: &Theme) -> Vec<Span<'_>> {
        let label_style = theme.components.stats_panel.labels;
        let value_style = match self.style_type {
            StatusItemType::Normal => theme.components.stats_panel.values,
            StatusItemType::Good => theme.components.stats_panel.good_values,
            StatusItemType::Poor => theme.components.stats_panel.poor_values,
            StatusItemType::Warning => theme.typography.special.warning,
            StatusItemType::Error => theme.typography.special.error,
        };

        vec![
            Span::styled(&self.label, label_style),
            Span::styled(": ", label_style),
            Span::styled(&self.value, value_style),
            Span::styled(" ", Style::default()),
        ]
    }
}

/// Status item style types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatusItemType {
    Normal,
    Good,
    Poor,
    Warning,
    Error,
}

/// Help widget for displaying keybindings and instructions
pub struct HelpWidget {
    /// Help sections
    sections: Vec<HelpSection>,
    /// Whether to show as overlay
    show_as_overlay: bool,
}

impl HelpWidget {
    /// Create a new help widget
    pub fn new() -> Self {
        Self {
            sections: Vec::new(),
            show_as_overlay: false,
        }
    }

    /// Add a help section
    pub fn add_section(mut self, section: HelpSection) -> Self {
        self.sections.push(section);
        self
    }

    /// Show as overlay (modal)
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.show_as_overlay = overlay;
        self
    }

    /// Add common keyboard shortcuts
    pub fn add_common_shortcuts(self) -> Self {
        self.add_section(HelpSection {
            title: "Navigation".to_string(),
            items: vec![
                HelpItem::new("Escape", "Cancel/Exit"),
                HelpItem::new("Ctrl+C", "Quit application"),
                HelpItem::new("?", "Show/hide help"),
            ],
        })
    }
}

impl Widget for HelpWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let mut area = area;

        // If showing as overlay, create a centered modal
        if self.show_as_overlay {
            let popup_area = centered_rect(80, 80, area);
            RatatuiWidget::render(Clear, popup_area, buf);
            area = popup_area;
        }

        let sections_height = self.sections.len() as u16 * 2; // Title + items
        let items_height: u16 = self.sections.iter().map(|s| s.items.len() as u16).sum();
        let total_height = sections_height + items_height + 2; // Borders

        let help_area = if area.height > total_height {
            centered_rect(100, (total_height * 100) / area.height, area)
        } else {
            area
        };

        let block = Block::default()
            .title(Line::from("Help").alignment(Alignment::Center))
            .borders(Borders::ALL)
            .border_style(theme.components.borders.focused);

        let inner = block.inner(help_area);
        RatatuiWidget::render(block, help_area, buf);

        let mut y_offset = 0;

        for section in &self.sections {
            if y_offset >= inner.height {
                break;
            }

            // Render section title
            let title_area = Rect {
                x: inner.x,
                y: inner.y + y_offset,
                width: inner.width,
                height: 1,
            };
            let title = Paragraph::new(Line::from(Span::styled(
                &section.title,
                theme.typography.headings.subsection,
            )));
            RatatuiWidget::render(title, title_area, buf);
            y_offset += 2;

            // Render section items
            for item in &section.items {
                if y_offset >= inner.height {
                    break;
                }

                let item_area = Rect {
                    x: inner.x + 2,
                    y: inner.y + y_offset,
                    width: inner.width.saturating_sub(2),
                    height: 1,
                };

                let spans = vec![
                    Span::styled(&item.key, theme.typography.special.highlight),
                    Span::styled(" - ", theme.typography.default),
                    Span::styled(&item.description, theme.typography.default),
                ];

                let paragraph = Paragraph::new(Line::from(spans));
                RatatuiWidget::render(paragraph, item_area, buf);
                y_offset += 1;
            }
        }
    }

    fn min_size(&self) -> (u16, u16) {
        let separator_length = 5; // " - " plus padding
        let min_help_width = MIN_CONTENT_WIDTH * 2;
        let min_help_height = 10;
        let border_padding = 4;
        let section_padding = 2;

        let width = self
            .sections
            .iter()
            .flat_map(|s| s.items.iter())
            .map(|item| item.key.len() + item.description.len() + separator_length)
            .max()
            .unwrap_or(min_help_width as usize) as u16;

        let height = self
            .sections
            .iter()
            .map(|s| s.items.len() + section_padding)
            .sum::<usize>() as u16
            + border_padding;

        (width.max(min_help_width), height.max(min_help_height))
    }
}

impl Default for HelpWidget {
    fn default() -> Self {
        Self::new()
    }
}

/// Help section containing related help items
pub struct HelpSection {
    /// Section title
    pub title: String,
    /// Help items in this section
    pub items: Vec<HelpItem>,
}

/// Individual help item
pub struct HelpItem {
    /// Key or command
    pub key: String,
    /// Description of what it does
    pub description: String,
}

impl HelpItem {
    /// Create a new help item
    pub fn new(key: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            description: description.into(),
        }
    }
}

/// Utility function to create centered rectangle
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Clamp percentages to valid ranges
    let safe_percent_x = percent_x.clamp(1, 100);
    let safe_percent_y = percent_y.clamp(1, 100);

    let margin_x = (100 - safe_percent_x) / 2;
    let margin_y = (100 - safe_percent_y) / 2;

    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(margin_y),
            Constraint::Percentage(safe_percent_y),
            Constraint::Percentage(margin_y),
        ])
        .split(r);

    // Safety check for layout chunks
    if popup_layout.len() < 2 {
        return r; // Fallback to full area
    }

    let horizontal_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(margin_x),
            Constraint::Percentage(safe_percent_x),
            Constraint::Percentage(margin_x),
        ])
        .split(popup_layout[1]);

    // Safety check for horizontal chunks
    if horizontal_layout.len() < 2 {
        return popup_layout[1]; // Fallback to vertical center
    }

    horizontal_layout[1]
}

/// Create a styled block with the given border state
pub fn create_block<'a>(
    title: Option<&'a str>,
    border_state: BorderState,
    theme: &'a Theme,
) -> Block<'a> {
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme.border_style(border_state));

    if let Some(title_text) = title {
        block = block.title(Line::from(title_text).alignment(Alignment::Center));
    }

    block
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

    /// Minimal widget used to exercise container layout and trait defaults
    struct MarkerWidget {
        marker: char,
    }

    impl Widget for MarkerWidget {
        fn render(&mut self, area: Rect, buf: &mut Buffer, _theme: &Theme) {
            if area.width > 0 && area.height > 0 {
                buf.get_mut(area.x, area.y).set_char(self.marker);
            }
        }
    }

    #[test]
    fn test_title_bar_creation() {
        let title_bar = TitleBarWidget::new("Test Title")
            .subtitle("Test Subtitle")
            .show_icon(false)
            .center(false);

        assert_eq!(title_bar.title, "Test Title");
        assert_eq!(title_bar.subtitle, Some("Test Subtitle".to_string()));
        assert!(!title_bar.show_icon);
        assert!(!title_bar.center);
    }

    #[test]
    fn test_status_bar_creation() {
        let status_bar = StatusBarWidget::new()
            .add_left(StatusItem::new("Time", "01:30"))
            .add_center(StatusItem::new("Progress", "50%"))
            .add_right(StatusItem::new("WPM", "45").style(StatusItemType::Good));

        assert_eq!(status_bar.left_items.len(), 1);
        assert_eq!(status_bar.center_items.len(), 1);
        assert_eq!(status_bar.right_items.len(), 1);
    }

    #[test]
    fn test_help_widget() {
        let help = HelpWidget::new()
            .add_section(HelpSection {
                title: "Test Section".to_string(),
                items: vec![HelpItem::new("Ctrl+C", "Quit")],
            })
            .overlay(true);

        assert_eq!(help.sections.len(), 1);
        assert!(help.show_as_overlay);
    }

    #[test]
    fn test_status_item_spans() {
        let theme = Theme::default();
        let item = StatusItem::new("Test", "Value").style(StatusItemType::Good);
        let spans = item.to_spans(&theme);

        assert_eq!(spans.len(), 4); // label, colon, value, space
        assert_eq!(spans[0].content, "Test");
        assert_eq!(spans[2].content, "Value");
    }

    #[test]
    fn test_centered_rect() {
        let area = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 50,
        };
        let centered = centered_rect(50, 50, area);

        assert_eq!(centered.width, 50);
        assert_eq!(centered.height, 25);
        assert_eq!(centered.x, 25);
        assert_eq!(centered.y, 13); // (50 - 25) / 2 = 12 + rounding
    }

    #[test]
    fn test_centered_rect_edge_cases() {
        let small_area = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };

        // Test with extreme percentages
        let result1 = centered_rect(0, 0, small_area);
        assert_eq!(result1.width, 1); // Should clamp to minimum

        let result2 = centered_rect(150, 150, small_area);
        assert_eq!(result2.width, 1); // Should clamp to maximum
    }

    #[test]
    fn test_container_widget() {
        let container = ContainerWidget::new(Direction::Vertical);
        assert_eq!(container.direction, Direction::Vertical);
        assert_eq!(container.children.len(), 0);
        assert_eq!(container.constraints.len(), 0);
    }

    #[test]
    fn test_widget_trait_defaults() {
        let mut widget = MarkerWidget { marker: 'X' };
        assert_eq!(widget.min_size(), (MIN_CONTENT_WIDTH, MIN_CONTENT_HEIGHT));

        let available = Rect::new(0, 0, 42, 17);
        assert_eq!(widget.preferred_size(available), (42, 17));

        let event = crossterm::event::Event::Resize(80, 24);
        assert!(!widget.handle_event(&event));

        // Default update is a no-op and must not panic
        widget.update();
    }

    #[test]
    fn test_container_render_empty_is_noop() {
        let theme = Theme::default();
        let mut container = ContainerWidget::new(Direction::Vertical);
        let area = Rect::new(0, 0, 10, 4);
        let mut buf = Buffer::empty(area);

        container.render(area, &mut buf, &theme);
        assert_eq!(buffer_row(&buf, 0), " ".repeat(10));
    }

    #[test]
    fn test_container_render_children() {
        let theme = Theme::default();
        let mut container = ContainerWidget::new(Direction::Vertical)
            .add_child(
                Box::new(MarkerWidget { marker: 'A' }),
                Constraint::Length(1),
            )
            .add_child(
                Box::new(MarkerWidget { marker: 'B' }),
                Constraint::Length(1),
            )
            .margin(Margin {
                vertical: 1,
                horizontal: 1,
            });

        let area = Rect::new(0, 0, 10, 6);
        let mut buf = Buffer::empty(area);
        container.render(area, &mut buf, &theme);

        // Children render inside the margin, stacked vertically
        assert_eq!(buf[(1, 1)].symbol(), "A");
        assert_eq!(buf[(1, 2)].symbol(), "B");
    }

    #[test]
    fn test_title_bar_render_centered_with_icon_and_subtitle() {
        let theme = Theme::default();
        let mut title_bar = TitleBarWidget::new("Trainer").subtitle("Session");

        let area = Rect::new(0, 0, 40, 2);
        let mut buf = Buffer::empty(area);
        title_bar.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Trainer"));
        assert!(buffer_contains(&buf, "- Session"));
    }

    #[test]
    fn test_title_bar_render_left_without_icon() {
        let theme = Theme::default();
        let mut title_bar = TitleBarWidget::new("Plain").show_icon(false).center(false);

        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        title_bar.render(area, &mut buf, &theme);

        assert!(buffer_row(&buf, 0).starts_with("Plain"));
    }

    #[test]
    fn test_title_bar_min_size() {
        let with_extras = TitleBarWidget::new("Very Long Application Title").subtitle("Subtitle");
        let (width, height) = with_extras.min_size();
        assert!(width > MIN_CONTENT_WIDTH);
        assert_eq!(height, TITLE_BAR_HEIGHT);

        let short = TitleBarWidget::new("Hi").show_icon(false);
        assert_eq!(short.min_size(), (MIN_CONTENT_WIDTH, TITLE_BAR_HEIGHT));
    }

    #[test]
    fn test_status_bar_render_all_sections() {
        let theme = Theme::default();
        let mut status_bar = StatusBarWidget::default()
            .add_left(StatusItem::new("Time", "01:30"))
            .add_center(StatusItem::new("Progress", "50%"))
            .add_right(StatusItem::new("WPM", "45").style(StatusItemType::Warning));

        let area = Rect::new(0, 0, 60, 2);
        let mut buf = Buffer::empty(area);
        status_bar.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Time: 01:30"));
        assert!(buffer_contains(&buf, "Progress: 50%"));
        assert!(buffer_contains(&buf, "WPM: 45"));
    }

    #[test]
    fn test_status_bar_render_empty_sections() {
        let theme = Theme::default();
        let mut status_bar = StatusBarWidget::new();

        let area = Rect::new(0, 0, 30, 2);
        let mut buf = Buffer::empty(area);
        status_bar.render(area, &mut buf, &theme);

        // No items means no text is rendered
        assert_eq!(buffer_row(&buf, 0), " ".repeat(30));
        assert_eq!(
            status_bar.min_size(),
            (MIN_CONTENT_WIDTH * 2, STATUS_BAR_HEIGHT)
        );
    }

    #[test]
    fn test_status_item_span_styles() {
        let theme = Theme::default();
        for style_type in [
            StatusItemType::Normal,
            StatusItemType::Good,
            StatusItemType::Poor,
            StatusItemType::Warning,
            StatusItemType::Error,
        ] {
            let item = StatusItem::new("Label", "Value").style(style_type);
            let spans = item.to_spans(&theme);
            assert_eq!(spans.len(), 4);
        }
    }

    #[test]
    fn test_help_widget_render_overlay() {
        let theme = Theme::default();
        let mut help = HelpWidget::default()
            .add_common_shortcuts()
            .add_section(HelpSection {
                title: "Session".to_string(),
                items: vec![
                    HelpItem::new("p", "Pause session"),
                    HelpItem::new("r", "Resume session"),
                ],
            })
            .overlay(true);

        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Help"));
        assert!(buffer_contains(&buf, "Navigation"));
        assert!(buffer_contains(&buf, "Ctrl+C"));
        assert!(buffer_contains(&buf, "Pause session"));
    }

    #[test]
    fn test_help_widget_render_small_area() {
        let theme = Theme::default();
        let mut help = HelpWidget::new().add_common_shortcuts();

        // Area smaller than the total help height truncates rendering
        let area = Rect::new(0, 0, 30, 4);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Help"));
    }

    #[test]
    fn test_help_widget_min_size() {
        let empty = HelpWidget::new();
        let (width, height) = empty.min_size();
        assert_eq!(width, MIN_CONTENT_WIDTH * 2);
        assert_eq!(height, 10);

        let populated = HelpWidget::new().add_common_shortcuts();
        let (pop_width, pop_height) = populated.min_size();
        assert!(pop_width >= MIN_CONTENT_WIDTH * 2);
        assert!(pop_height >= 9);
    }

    #[test]
    fn test_create_block_with_and_without_title() {
        let theme = Theme::default();
        let area = Rect::new(0, 0, 20, 5);

        let titled = create_block(Some("Titled"), BorderState::Focused, &theme);
        let mut buf = Buffer::empty(area);
        RatatuiWidget::render(titled, area, &mut buf);
        assert!(buffer_contains(&buf, "Titled"));

        let untitled = create_block(None, BorderState::Normal, &theme);
        let inner = untitled.inner(area);
        assert_eq!(inner, Rect::new(1, 1, 18, 3));
    }
}
