//! Simplified test utilities for UI components
//!
//! Provides essential testing infrastructure for UI components with
//! a focus on simplicity and maintainability.

use crate::ui::theme::Theme;
use crate::ui::traits::*;
use crate::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{backend::TestBackend, Terminal};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Test context for UI component testing
pub struct UiTestContext {
    /// Mock terminal backend
    pub backend: TestBackend,
    /// Terminal instance for testing
    pub terminal: Terminal<TestBackend>,
    /// Mock event queue
    pub event_queue: VecDeque<Event>,
    /// Test theme
    pub theme: Theme,
    /// Test start time
    pub start_time: Instant,
}

impl UiTestContext {
    /// Create a new test context with specified dimensions
    pub fn new(width: u16, height: u16) -> Self {
        let backend = TestBackend::new(width, height);
        let terminal = Terminal::new(backend.clone()).expect("Failed to create test terminal");

        Self {
            backend,
            terminal,
            event_queue: VecDeque::new(),
            theme: Theme::default(),
            start_time: Instant::now(),
        }
    }

    /// Create a standard 80x24 test context
    pub fn standard() -> Self {
        Self::new(80, 24)
    }

    /// Add a key press event
    pub fn key_press(&mut self, key: KeyCode) {
        self.event_queue.push_back(Event::Key(KeyEvent::new(key, KeyModifiers::NONE)));
    }

    /// Add a character input event
    pub fn type_char(&mut self, ch: char) {
        self.event_queue.push_back(Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)));
    }

    /// Add a string of character events
    pub fn type_string(&mut self, text: &str) {
        for ch in text.chars() {
            self.type_char(ch);
        }
    }

    /// Get the current buffer content as string
    pub fn buffer_content(&self) -> String {
        self.backend.buffer().content()
    }

    /// Clear the event queue
    pub fn clear_events(&mut self) {
        self.event_queue.clear();
    }

    /// Check if event queue is empty
    pub fn has_events(&self) -> bool {
        !self.event_queue.is_empty()
    }
}

/// Mock display manager for testing
pub struct MockDisplayManager {
    /// Messages that were displayed
    pub messages: Vec<String>,
    /// Current dimensions
    pub dimensions: (u16, u16),
    /// Whether the display is ready
    pub is_ready: bool,
}

impl MockDisplayManager {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            dimensions: (80, 24),
            is_ready: true,
        }
    }

    /// Get the last message
    pub fn last_message(&self) -> Option<&String> {
        self.messages.last()
    }

    /// Clear all recorded messages
    pub fn clear_messages(&mut self) {
        self.messages.clear();
    }
}

impl DisplayManager for MockDisplayManager {
    fn clear(&mut self) -> Result<()> {
        self.messages.clear();
        Ok(())
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        self.messages.push(message.to_string());
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        self.messages.push(format!("ERROR: {}", error));
        Ok(())
    }

    fn show_success(&mut self, message: &str) -> Result<()> {
        self.messages.push(format!("SUCCESS: {}", message));
        Ok(())
    }

    fn show_warning(&mut self, message: &str) -> Result<()> {
        self.messages.push(format!("WARNING: {}", message));
        Ok(())
    }

    fn dimensions(&self) -> Result<(u16, u16)> {
        Ok(self.dimensions)
    }

    fn is_ready(&self) -> bool {
        self.is_ready
    }
}

/// Mock event handler for testing
pub struct MockEventHandler {
    /// Queue of events to return
    pub events: VecDeque<Event>,
}

impl MockEventHandler {
    pub fn new() -> Self {
        Self {
            events: VecDeque::new(),
        }
    }

    /// Add an event to the mock queue
    pub fn add_event(&mut self, event: Event) {
        self.events.push_back(event);
    }
}

impl EventHandler for MockEventHandler {
    fn poll_event(&mut self, _timeout: Duration) -> Result<Option<Event>> {
        Ok(self.events.pop_front())
    }

    fn wait_for_key(&mut self) -> Result<Event> {
        Ok(self.events.pop_front().unwrap_or(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        ))
    }

    fn has_events(&self) -> Result<bool> {
        Ok(!self.events.is_empty())
    }
}

/// Test assertion helpers
pub struct UiAssertions;

impl UiAssertions {
    /// Assert that buffer contains specific text
    pub fn assert_buffer_contains(context: &UiTestContext, text: &str) {
        let content = context.buffer_content();
        assert!(
            content.contains(text),
            "Buffer does not contain expected text '{}'. Buffer content: '{}'",
            text,
            content
        );
    }

    /// Assert that display manager received specific message
    pub fn assert_message_displayed(manager: &MockDisplayManager, message: &str) {
        let found = manager.messages.iter().any(|msg| msg.contains(message));
        assert!(
            found,
            "Expected message '{}' not found. Messages: {:?}",
            message,
            manager.messages
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_context_creation() {
        let context = UiTestContext::new(40, 20);
        assert_eq!(context.backend.size().width, 40);
        assert_eq!(context.backend.size().height, 20);
    }

    #[test]
    fn test_mock_display_manager() {
        let mut manager = MockDisplayManager::new();
        manager.show_message("Test message").unwrap();
        assert_eq!(manager.last_message(), Some(&"Test message".to_string()));
    }

    #[test]
    fn test_mock_event_handler() {
        let mut handler = MockEventHandler::new();
        handler.add_event(Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE)));
        assert!(handler.has_events().unwrap());
    }
}
