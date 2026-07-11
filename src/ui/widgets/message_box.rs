//! Message box widget for notifications, dialogs, and user prompts
//!
//! Provides modal dialogs, notification boxes, and interactive prompts
//! with customizable styling and behavior.

use crate::ui::theme::Theme;
use crate::ui::widgets::{centered_rect, create_block, Widget};
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::Text,
    widgets::{Clear, Paragraph, Widget as RatatuiWidget, Wrap},
};

/// Message box widget for dialogs and notifications
pub struct MessageBoxWidget {
    /// Message content
    message: String,
    /// Message box type
    box_type: MessageBoxType,
    /// Widget title
    title: Option<String>,
    /// Available buttons
    buttons: Vec<MessageButton>,
    /// Currently selected button index
    selected_button: usize,
    /// Whether the message box is visible
    visible: bool,
    /// Whether to show as modal (overlay)
    modal: bool,
    /// Auto-dismiss timeout
    auto_dismiss_timeout: Option<std::time::Duration>,
    /// Creation time for auto-dismiss
    created_at: std::time::Instant,
    /// Custom width percentage (for modal)
    width_percent: u16,
    /// Custom height percentage (for modal)
    height_percent: u16,
}

/// Message box types with different visual styles
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MessageBoxType {
    /// Informational message
    Info,
    /// Success message
    Success,
    /// Warning message
    Warning,
    /// Error message
    Error,
    /// Confirmation dialog
    Confirm,
    /// Custom styled message
    Custom,
}

/// Message box button
#[derive(Debug, Clone, PartialEq)]
pub struct MessageButton {
    /// Button label
    pub label: String,
    /// Button result when clicked
    pub result: MessageResult,
    /// Whether this is the default button
    pub is_default: bool,
}

/// Message box result
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MessageResult {
    /// User clicked OK
    Ok,
    /// User clicked Cancel
    Cancel,
    /// User clicked Yes
    Yes,
    /// User clicked No
    No,
    /// User dismissed the dialog
    Dismissed,
    /// Custom result
    Custom(i32),
}

impl MessageBoxWidget {
    /// Create a new message box
    pub fn new(message: impl Into<String>, box_type: MessageBoxType) -> Self {
        let buttons = match box_type {
            MessageBoxType::Info
            | MessageBoxType::Success
            | MessageBoxType::Warning
            | MessageBoxType::Error => {
                vec![MessageButton::ok()]
            }
            MessageBoxType::Confirm => {
                vec![MessageButton::yes(), MessageButton::no()]
            }
            MessageBoxType::Custom => Vec::new(),
        };

        Self {
            message: message.into(),
            box_type,
            title: None,
            buttons,
            selected_button: 0,
            visible: true,
            modal: true,
            auto_dismiss_timeout: None,
            created_at: std::time::Instant::now(),
            width_percent: 60,
            height_percent: 40,
        }
    }

    /// Create an info message box
    pub fn info(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Info)
    }

    /// Create a success message box
    pub fn success(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Success)
    }

    /// Create a warning message box
    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Warning)
    }

    /// Create an error message box
    pub fn error(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Error)
    }

    /// Create a confirmation dialog
    pub fn confirm(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Confirm)
    }

    /// Set widget title
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = Some(title.into());
        self
    }

    /// Set custom buttons
    pub fn buttons(&mut self, buttons: Vec<MessageButton>) -> &mut Self {
        self.buttons = buttons;
        if self.selected_button >= self.buttons.len() {
            self.selected_button = 0;
        }
        self
    }

    /// Add a button
    pub fn add_button(&mut self, button: MessageButton) -> &mut Self {
        self.buttons.push(button);
        self
    }

    /// Set visibility
    pub fn set_visible(&mut self, visible: bool) -> &mut Self {
        self.visible = visible;
        self
    }

    /// Set modal behavior
    pub fn modal(&mut self, modal: bool) -> &mut Self {
        self.modal = modal;
        self
    }

    /// Set auto-dismiss timeout
    pub fn auto_dismiss(&mut self, timeout: std::time::Duration) -> &mut Self {
        self.auto_dismiss_timeout = Some(timeout);
        self
    }

    /// Set modal size
    pub fn size(&mut self, width_percent: u16, height_percent: u16) -> &mut Self {
        self.width_percent = width_percent.clamp(20, 100);
        self.height_percent = height_percent.clamp(20, 100);
        self
    }

    /// Check if message box should auto-dismiss
    pub fn should_auto_dismiss(&self) -> bool {
        if let Some(timeout) = self.auto_dismiss_timeout {
            self.created_at.elapsed() >= timeout
        } else {
            false
        }
    }

    /// Get the current selection
    pub fn selected_result(&self) -> Option<MessageResult> {
        self.buttons.get(self.selected_button).map(|b| b.result)
    }

    /// Move to next button
    pub fn next_button(&mut self) {
        if !self.buttons.is_empty() {
            self.selected_button = (self.selected_button + 1) % self.buttons.len();
        }
    }

    /// Move to previous button
    pub fn prev_button(&mut self) {
        if !self.buttons.is_empty() {
            self.selected_button = if self.selected_button == 0 {
                self.buttons.len() - 1
            } else {
                self.selected_button - 1
            };
        }
    }

    /// Get message box icon based on type
    fn get_icon(&self) -> &'static str {
        match self.box_type {
            MessageBoxType::Info => "ℹ️",
            MessageBoxType::Success => "✅",
            MessageBoxType::Warning => "⚠️",
            MessageBoxType::Error => "❌",
            MessageBoxType::Confirm => "❓",
            MessageBoxType::Custom => "",
        }
    }

    /// Get message box style based on type
    fn get_message_style(&self, theme: &Theme) -> Style {
        match self.box_type {
            MessageBoxType::Info => theme.typography.special.info,
            MessageBoxType::Success => theme.typography.special.success,
            MessageBoxType::Warning => theme.typography.special.warning,
            MessageBoxType::Error => theme.typography.special.error,
            MessageBoxType::Confirm => theme.typography.default,
            MessageBoxType::Custom => theme.typography.default,
        }
    }

    /// Get border style based on type
    fn get_border_state(&self) -> crate::ui::theme::BorderState {
        match self.box_type {
            MessageBoxType::Info => crate::ui::theme::BorderState::Normal,
            MessageBoxType::Success => crate::ui::theme::BorderState::Success,
            MessageBoxType::Warning => crate::ui::theme::BorderState::Normal,
            MessageBoxType::Error => crate::ui::theme::BorderState::Error,
            MessageBoxType::Confirm => crate::ui::theme::BorderState::Focused,
            MessageBoxType::Custom => crate::ui::theme::BorderState::Normal,
        }
    }

    /// Render buttons
    fn render_buttons(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if self.buttons.is_empty() || area.height == 0 {
            return;
        }

        // Calculate button layout
        let total_button_width: usize = self
            .buttons
            .iter()
            .map(|b| b.label.len() + 4) // +4 for brackets and spaces
            .sum();

        let spacing = if self.buttons.len() > 1 {
            (area.width as usize).saturating_sub(total_button_width)
                / (self.buttons.len() - 1).max(1)
        } else {
            0
        };

        let mut x_offset = 0;
        for (i, button) in self.buttons.iter().enumerate() {
            let is_selected = i == self.selected_button;
            let button_text = if is_selected {
                format!("[ {} ]", button.label)
            } else {
                format!("  {}  ", button.label)
            };

            let button_style = if is_selected {
                if button.is_default {
                    theme.components.interactive.active
                } else {
                    theme.components.interactive.hover
                }
            } else if button.is_default {
                theme
                    .components
                    .interactive
                    .normal
                    .add_modifier(Modifier::BOLD)
            } else {
                theme.components.interactive.normal
            };

            // Render button text
            let button_len = button_text.len() as u16;
            if area.x + x_offset as u16 + button_len <= area.x + area.width {
                for (j, ch) in button_text.chars().enumerate() {
                    let x = area.x + x_offset as u16 + j as u16;
                    if x < area.x + area.width {
                        buf[(x, area.y)].set_char(ch).set_style(button_style);
                    }
                }
            }

            x_offset += button_text.len() + spacing;
        }
    }
}

impl Widget for MessageBoxWidget {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if !self.visible {
            return;
        }

        // Auto-dismiss check
        if self.should_auto_dismiss() {
            self.visible = false;
            return;
        }

        let render_area = if self.modal {
            // Create modal overlay
            let popup_area = centered_rect(self.width_percent, self.height_percent, area);
            RatatuiWidget::render(Clear, popup_area, buf);
            popup_area
        } else {
            area
        };

        // Create main block
        let border_state = self.get_border_state();
        let block = create_block(self.title.as_deref(), border_state, theme);
        let inner_area = block.inner(render_area);
        RatatuiWidget::render(block, render_area, buf);

        if inner_area.height < 3 {
            return; // Not enough space
        }

        // Layout: icon + message area + buttons
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),    // Message area
                Constraint::Length(1), // Spacing
                Constraint::Length(1), // Buttons
            ])
            .split(inner_area);

        if chunks.len() >= 3 {
            // Render message with icon
            let icon = self.get_icon();
            let message_text = if icon.is_empty() {
                self.message.clone()
            } else {
                format!("{} {}", icon, self.message)
            };

            let message_style = self.get_message_style(theme);
            let paragraph = Paragraph::new(Text::from(message_text))
                .style(message_style)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true });

            RatatuiWidget::render(paragraph, chunks[0], buf);

            // Render buttons
            self.render_buttons(chunks[2], buf, theme);
        }
    }

    fn min_size(&self) -> (u16, u16) {
        let message_lines = self.message.lines().count().max(1) as u16;
        let button_width = if self.buttons.is_empty() {
            0
        } else {
            self.buttons
                .iter()
                .map(|b| b.label.len() + 4)
                .sum::<usize>() as u16
                + (self.buttons.len().saturating_sub(1) * 2) as u16
        };

        let min_width = button_width.max(self.message.len() as u16).max(20);
        let min_height = message_lines + if self.buttons.is_empty() { 2 } else { 4 };

        (min_width, min_height)
    }

    fn handle_event(&mut self, event: &Event) -> bool {
        if !self.visible || self.buttons.is_empty() {
            return false;
        }

        match event {
            Event::Key(KeyEvent { code, .. }) => {
                match code {
                    KeyCode::Left | KeyCode::Char('h') => {
                        self.prev_button();
                        true
                    }
                    KeyCode::Right | KeyCode::Char('l') => {
                        self.next_button();
                        true
                    }
                    KeyCode::Tab => {
                        self.next_button();
                        true
                    }
                    KeyCode::BackTab => {
                        self.prev_button();
                        true
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        // Button was "clicked"
                        true
                    }
                    KeyCode::Esc => {
                        self.visible = false;
                        true
                    }
                    KeyCode::Char('y') | KeyCode::Char('Y')
                        // Quick yes for confirm dialogs
                        if self.box_type == MessageBoxType::Confirm => {
                            self.selected_button = self.buttons.iter()
                                .position(|b| b.result == MessageResult::Yes)
                                .unwrap_or(0);
                            true
                        }
                    KeyCode::Char('n') | KeyCode::Char('N')
                        // Quick no for confirm dialogs
                        if self.box_type == MessageBoxType::Confirm => {
                            self.selected_button = self.buttons.iter()
                                .position(|b| b.result == MessageResult::No)
                                .unwrap_or(0);
                            true
                        }
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

impl MessageButton {
    /// Create an OK button
    pub fn ok() -> Self {
        Self {
            label: "OK".to_string(),
            result: MessageResult::Ok,
            is_default: true,
        }
    }

    /// Create a Cancel button
    pub fn cancel() -> Self {
        Self {
            label: "Cancel".to_string(),
            result: MessageResult::Cancel,
            is_default: false,
        }
    }

    /// Create a Yes button
    pub fn yes() -> Self {
        Self {
            label: "Yes".to_string(),
            result: MessageResult::Yes,
            is_default: true,
        }
    }

    /// Create a No button
    pub fn no() -> Self {
        Self {
            label: "No".to_string(),
            result: MessageResult::No,
            is_default: false,
        }
    }

    /// Create a custom button
    pub fn custom(label: impl Into<String>, result: MessageResult) -> Self {
        Self {
            label: label.into(),
            result,
            is_default: false,
        }
    }

    /// Set as default button
    pub fn default(mut self) -> Self {
        self.is_default = true;
        self
    }
}

/// Builder for message box widget
pub struct MessageBoxBuilder {
    widget: MessageBoxWidget,
}

impl MessageBoxBuilder {
    /// Start building a message box
    pub fn new(message: impl Into<String>, box_type: MessageBoxType) -> Self {
        Self {
            widget: MessageBoxWidget::new(message, box_type),
        }
    }

    /// Create info message box
    pub fn info(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Info)
    }

    /// Create success message box
    pub fn success(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Success)
    }

    /// Create warning message box
    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Warning)
    }

    /// Create error message box
    pub fn error(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Error)
    }

    /// Create confirmation dialog
    pub fn confirm(message: impl Into<String>) -> Self {
        Self::new(message, MessageBoxType::Confirm)
    }

    /// Set title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.widget.title(title);
        self
    }

    /// Set buttons
    pub fn buttons(mut self, buttons: Vec<MessageButton>) -> Self {
        self.widget.buttons(buttons);
        self
    }

    /// Set modal behavior
    pub fn modal(mut self, modal: bool) -> Self {
        self.widget.modal(modal);
        self
    }

    /// Set auto-dismiss timeout
    pub fn auto_dismiss(mut self, timeout: std::time::Duration) -> Self {
        self.widget.auto_dismiss(timeout);
        self
    }

    /// Set modal size
    pub fn size(mut self, width_percent: u16, height_percent: u16) -> Self {
        self.widget.size(width_percent, height_percent);
        self
    }

    /// Build the widget
    pub fn build(self) -> MessageBoxWidget {
        self.widget
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{BorderState, Theme};
    use crossterm::event::KeyModifiers;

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

    /// Build a key event for the given code
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn test_message_box_creation() {
        let msg_box = MessageBoxWidget::info("Test message");
        assert_eq!(msg_box.message, "Test message");
        assert_eq!(msg_box.box_type, MessageBoxType::Info);
        assert!(msg_box.visible);
        assert!(msg_box.modal);
    }

    #[test]
    fn test_message_types() {
        let info = MessageBoxWidget::info("Info");
        assert_eq!(info.box_type, MessageBoxType::Info);
        assert_eq!(info.buttons.len(), 1);
        assert_eq!(info.buttons[0].result, MessageResult::Ok);

        let confirm = MessageBoxWidget::confirm("Confirm?");
        assert_eq!(confirm.box_type, MessageBoxType::Confirm);
        assert_eq!(confirm.buttons.len(), 2);
    }

    #[test]
    fn test_button_navigation() {
        let mut msg_box = MessageBoxWidget::confirm("Test?");
        assert_eq!(msg_box.selected_button, 0);

        msg_box.next_button();
        assert_eq!(msg_box.selected_button, 1);

        msg_box.next_button();
        assert_eq!(msg_box.selected_button, 0); // Wraps around

        msg_box.prev_button();
        assert_eq!(msg_box.selected_button, 1);
    }

    #[test]
    fn test_button_creation() {
        let ok = MessageButton::ok();
        assert_eq!(ok.label, "OK");
        assert_eq!(ok.result, MessageResult::Ok);
        assert!(ok.is_default);

        let custom = MessageButton::custom("Save", MessageResult::Custom(1)).default();
        assert_eq!(custom.label, "Save");
        assert_eq!(custom.result, MessageResult::Custom(1));
        assert!(custom.is_default);
    }

    #[test]
    fn test_auto_dismiss() {
        let mut msg_box = MessageBoxWidget::info("Test");
        msg_box.auto_dismiss(std::time::Duration::from_millis(1));

        // Should not auto-dismiss immediately
        assert!(!msg_box.should_auto_dismiss());

        // Wait a bit and check
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert!(msg_box.should_auto_dismiss());
    }

    #[test]
    fn test_builder_pattern() {
        let msg_box = MessageBoxBuilder::error("Error occurred")
            .title("System Error")
            .modal(false)
            .size(80, 60)
            .build();

        assert_eq!(msg_box.box_type, MessageBoxType::Error);
        assert_eq!(msg_box.title, Some("System Error".to_string()));
        assert!(!msg_box.modal);
        assert_eq!(msg_box.width_percent, 80);
        assert_eq!(msg_box.height_percent, 60);
    }

    #[test]
    fn test_message_icons() {
        let info = MessageBoxWidget::info("Info");
        assert_eq!(info.get_icon(), "ℹ️");

        let error = MessageBoxWidget::error("Error");
        assert_eq!(error.get_icon(), "❌");

        let success = MessageBoxWidget::success("Success");
        assert_eq!(success.get_icon(), "✅");

        let warning = MessageBoxWidget::warning("Warning");
        assert_eq!(warning.get_icon(), "⚠️");

        let confirm = MessageBoxWidget::confirm("Confirm?");
        assert_eq!(confirm.get_icon(), "❓");

        let custom = MessageBoxWidget::new("Custom", MessageBoxType::Custom);
        assert_eq!(custom.get_icon(), "");
    }

    #[test]
    fn test_message_styles_and_border_states() {
        let theme = Theme::default();

        let cases = [
            (MessageBoxType::Info, BorderState::Normal),
            (MessageBoxType::Success, BorderState::Success),
            (MessageBoxType::Warning, BorderState::Normal),
            (MessageBoxType::Error, BorderState::Error),
            (MessageBoxType::Confirm, BorderState::Focused),
            (MessageBoxType::Custom, BorderState::Normal),
        ];

        for (box_type, expected_border) in cases {
            let msg_box = MessageBoxWidget::new("msg", box_type);
            assert_eq!(msg_box.get_border_state(), expected_border);
            // Style lookup must not panic for any type
            let _ = msg_box.get_message_style(&theme);
        }
    }

    #[test]
    fn test_selected_result() {
        let msg_box = MessageBoxWidget::confirm("Sure?");
        assert_eq!(msg_box.selected_result(), Some(MessageResult::Yes));

        let mut confirm = MessageBoxWidget::confirm("Sure?");
        confirm.next_button();
        assert_eq!(confirm.selected_result(), Some(MessageResult::No));

        let empty = MessageBoxWidget::new("None", MessageBoxType::Custom);
        assert_eq!(empty.selected_result(), None);
    }

    #[test]
    fn test_button_navigation_with_no_buttons() {
        let mut msg_box = MessageBoxWidget::new("None", MessageBoxType::Custom);
        msg_box.next_button();
        msg_box.prev_button();
        assert_eq!(msg_box.selected_button, 0);
    }

    #[test]
    fn test_buttons_setter_resets_selection() {
        let mut msg_box = MessageBoxWidget::confirm("Sure?");
        msg_box.next_button();
        assert_eq!(msg_box.selected_button, 1);

        msg_box.buttons(vec![MessageButton::ok()]);
        assert_eq!(msg_box.selected_button, 0);
        assert_eq!(msg_box.buttons.len(), 1);

        msg_box.add_button(MessageButton::cancel());
        assert_eq!(msg_box.buttons.len(), 2);
        assert_eq!(msg_box.buttons[1].result, MessageResult::Cancel);
    }

    #[test]
    fn test_standard_buttons() {
        let cancel = MessageButton::cancel();
        assert_eq!(cancel.label, "Cancel");
        assert_eq!(cancel.result, MessageResult::Cancel);
        assert!(!cancel.is_default);

        let yes = MessageButton::yes();
        assert_eq!(yes.result, MessageResult::Yes);
        assert!(yes.is_default);

        let no = MessageButton::no();
        assert_eq!(no.result, MessageResult::No);
        assert!(!no.is_default);
    }

    #[test]
    fn test_auto_dismiss_zero_timeout() {
        let mut msg_box = MessageBoxWidget::info("Test");
        assert!(!msg_box.should_auto_dismiss());

        // A zero timeout has always elapsed
        msg_box.auto_dismiss(std::time::Duration::ZERO);
        assert!(msg_box.should_auto_dismiss());
    }

    #[test]
    fn test_handle_event_navigation_keys() {
        let mut msg_box = MessageBoxWidget::confirm("Sure?");

        assert!(msg_box.handle_event(&key(KeyCode::Right)));
        assert_eq!(msg_box.selected_button, 1);

        assert!(msg_box.handle_event(&key(KeyCode::Left)));
        assert_eq!(msg_box.selected_button, 0);

        assert!(msg_box.handle_event(&key(KeyCode::Char('l'))));
        assert_eq!(msg_box.selected_button, 1);

        assert!(msg_box.handle_event(&key(KeyCode::Char('h'))));
        assert_eq!(msg_box.selected_button, 0);

        assert!(msg_box.handle_event(&key(KeyCode::Tab)));
        assert_eq!(msg_box.selected_button, 1);

        assert!(msg_box.handle_event(&key(KeyCode::BackTab)));
        assert_eq!(msg_box.selected_button, 0);
    }

    #[test]
    fn test_handle_event_activation_and_dismiss() {
        let mut msg_box = MessageBoxWidget::confirm("Sure?");

        assert!(msg_box.handle_event(&key(KeyCode::Enter)));
        assert!(msg_box.handle_event(&key(KeyCode::Char(' '))));

        assert!(msg_box.handle_event(&key(KeyCode::Esc)));
        assert!(!msg_box.visible);
    }

    #[test]
    fn test_handle_event_quick_confirm_shortcuts() {
        let mut msg_box = MessageBoxWidget::confirm("Sure?");

        assert!(msg_box.handle_event(&key(KeyCode::Char('n'))));
        assert_eq!(msg_box.selected_result(), Some(MessageResult::No));

        assert!(msg_box.handle_event(&key(KeyCode::Char('y'))));
        assert_eq!(msg_box.selected_result(), Some(MessageResult::Yes));

        assert!(msg_box.handle_event(&key(KeyCode::Char('N'))));
        assert_eq!(msg_box.selected_result(), Some(MessageResult::No));

        assert!(msg_box.handle_event(&key(KeyCode::Char('Y'))));
        assert_eq!(msg_box.selected_result(), Some(MessageResult::Yes));
    }

    #[test]
    fn test_handle_event_ignored_cases() {
        // Non-confirm dialogs don't consume y/n shortcuts
        let mut info = MessageBoxWidget::info("Info");
        assert!(!info.handle_event(&key(KeyCode::Char('y'))));
        assert!(!info.handle_event(&key(KeyCode::Char('x'))));
        assert!(!info.handle_event(&key(KeyCode::F(1))));

        // Non-key events are ignored
        assert!(!info.handle_event(&Event::Resize(80, 24)));

        // Hidden boxes ignore all events
        info.set_visible(false);
        assert!(!info.handle_event(&key(KeyCode::Enter)));

        // Boxes without buttons ignore all events
        let mut custom = MessageBoxWidget::new("None", MessageBoxType::Custom);
        assert!(!custom.handle_event(&key(KeyCode::Enter)));
    }

    #[test]
    fn test_render_modal_info() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::info("Saved successfully");
        msg_box.title("Notice");

        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Notice"));
        assert!(buffer_contains(&buf, "Saved successfully"));
        assert!(buffer_contains(&buf, "OK"));
    }

    #[test]
    fn test_render_non_modal_confirm() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::confirm("Overwrite file?");
        msg_box.modal(false);

        let area = Rect::new(0, 0, 40, 8);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Overwrite file?"));
        // Selected button is bracketed, unselected is padded
        assert!(buffer_contains(&buf, "[ Yes ]"));
        assert!(buffer_contains(&buf, "No"));
    }

    #[test]
    fn test_render_invisible_is_noop() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::info("Hidden");
        msg_box.set_visible(false);

        let area = Rect::new(0, 0, 40, 8);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(!buffer_contains(&buf, "Hidden"));
    }

    #[test]
    fn test_render_auto_dismisses_expired_box() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::info("Ephemeral");
        msg_box.auto_dismiss(std::time::Duration::ZERO);

        let area = Rect::new(0, 0, 40, 8);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(!msg_box.visible);
        assert!(!buffer_contains(&buf, "Ephemeral"));
    }

    #[test]
    fn test_render_area_too_small_for_content() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::info("Tiny");
        msg_box.modal(false);

        // Inner area is shorter than 3 rows, so only the border renders
        let area = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(!buffer_contains(&buf, "Tiny"));
    }

    #[test]
    fn test_render_custom_without_buttons() {
        let theme = Theme::default();
        let mut msg_box = MessageBoxWidget::new("Plain message", MessageBoxType::Custom);
        msg_box.modal(false);

        let area = Rect::new(0, 0, 40, 8);
        let mut buf = Buffer::empty(area);
        msg_box.render(area, &mut buf, &theme);

        assert!(buffer_contains(&buf, "Plain message"));
    }

    #[test]
    fn test_min_size() {
        let info = MessageBoxWidget::info("Hi");
        let (width, height) = info.min_size();
        assert!(width >= 20);
        assert_eq!(height, 5); // one message line + button padding

        let custom = MessageBoxWidget::new("Line one\nLine two", MessageBoxType::Custom);
        let (custom_width, custom_height) = custom.min_size();
        assert!(custom_width >= 18);
        assert_eq!(custom_height, 4); // two message lines + padding, no buttons
    }

    #[test]
    fn test_builder_extras() {
        let msg_box = MessageBoxBuilder::confirm("Proceed?")
            .buttons(vec![MessageButton::yes(), MessageButton::cancel()])
            .auto_dismiss(std::time::Duration::from_secs(3600))
            .size(5, 5)
            .build();

        assert_eq!(msg_box.buttons.len(), 2);
        assert!(msg_box.auto_dismiss_timeout.is_some());
        // Percentages are clamped to a sane minimum
        assert_eq!(msg_box.width_percent, 20);
        assert_eq!(msg_box.height_percent, 20);
        assert!(!msg_box.should_auto_dismiss());

        let info = MessageBoxBuilder::info("i").build();
        assert_eq!(info.box_type, MessageBoxType::Info);
        let success = MessageBoxBuilder::success("s").build();
        assert_eq!(success.box_type, MessageBoxType::Success);
        let warning = MessageBoxBuilder::warning("w").build();
        assert_eq!(warning.box_type, MessageBoxType::Warning);
    }
}
