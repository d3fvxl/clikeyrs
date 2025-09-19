//! Comprehensive test utilities for UI components and systems
//!
//! This module provides testing infrastructure for all UI components including
//! mock implementations, test fixtures, assertion helpers, and integration
//! test utilities.

use crate::ui::theme::Theme;
use crate::ui::traits::*;
use crate::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect, backend::TestBackend, Terminal};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub mod mocks;
pub mod fixtures;
pub mod assertions;
pub mod integration;

pub use mocks::*;
pub use fixtures::*;
pub use assertions::*;
pub use integration::*;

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

    /// Add an event to the test queue
    pub fn add_event(&mut self, event: Event) {
        self.event_queue.push_back(event);
    }

    /// Add multiple events to the test queue
    pub fn add_events(&mut self, events: Vec<Event>) {
        for event in events {
            self.event_queue.push_back(event);
        }
    }

    /// Add a key press event
    pub fn key_press(&mut self, key: KeyCode) {
        self.add_event(Event::Key(KeyEvent::new(key, KeyModifiers::NONE)));
    }

    /// Add a character input event
    pub fn type_char(&mut self, ch: char) {
        self.add_event(Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)));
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

    /// Get buffer at specific coordinates
    pub fn buffer_at(&self, x: u16, y: u16) -> Option<&ratatui::buffer::Cell> {
        if x < self.backend.size().width && y < self.backend.size().height {
            Some(self.backend.buffer().get(x, y))
        } else {
            None
        }
    }

    /// Resize the test terminal
    pub fn resize(&mut self, width: u16, height: u16) {
        self.backend.resize(Rect::new(0, 0, width, height));
    }

    /// Clear the event queue
    pub fn clear_events(&mut self) {
        self.event_queue.clear();
    }

    /// Check if event queue is empty
    pub fn has_events(&self) -> bool {
        !self.event_queue.is_empty()
    }

    /// Get elapsed time since context creation
    pub fn elapsed(&self) -> Duration {
        self.start_time.elapsed()
    }
}

/// Mock implementation of DisplayManager for testing
pub struct MockDisplayManager {
    /// Messages that were displayed
    pub messages: Vec<(String, MessageType)>,
    /// Current dimensions
    pub dimensions: (u16, u16),
    /// Whether the display is ready
    pub is_ready: bool,
    /// Whether operations should fail
    pub should_fail: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MessageType {
    Info,
    Error,
    Success,
    Warning,
}

impl MockDisplayManager {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            dimensions: (80, 24),
            is_ready: true,
            should_fail: false,
        }
    }

    /// Set whether operations should fail for testing error handling
    pub fn set_should_fail(&mut self, should_fail: bool) {
        self.should_fail = should_fail;
    }

    /// Get the last message of a specific type
    pub fn last_message_of_type(&self, msg_type: MessageType) -> Option<&String> {
        self.messages.iter()
            .rev()
            .find(|(_, t)| *t == msg_type)
            .map(|(msg, _)| msg)
    }

    /// Count messages of a specific type
    pub fn message_count(&self, msg_type: MessageType) -> usize {
        self.messages.iter().filter(|(_, t)| *t == msg_type).count()
    }

    /// Clear all recorded messages
    pub fn clear_messages(&mut self) {
        self.messages.clear();
    }
}

impl DisplayManager for MockDisplayManager {
    fn clear(&mut self) -> Result<()> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock clear failed".to_string()));
        }
        self.messages.clear();
        Ok(())
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock show_message failed".to_string()));
        }
        self.messages.push((message.to_string(), MessageType::Info));
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock show_error failed".to_string()));
        }
        self.messages.push((error.to_string(), MessageType::Error));
        Ok(())
    }

    fn show_success(&mut self, message: &str) -> Result<()> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock show_success failed".to_string()));
        }
        self.messages.push((message.to_string(), MessageType::Success));
        Ok(())
    }

    fn show_warning(&mut self, message: &str) -> Result<()> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock show_warning failed".to_string()));
        }
        self.messages.push((message.to_string(), MessageType::Warning));
        Ok(())
    }

    fn dimensions(&self) -> Result<(u16, u16)> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock dimensions failed".to_string()));
        }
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
    /// Whether operations should fail
    pub should_fail: bool,
    /// Default timeout for polling
    pub default_timeout: Duration,
}

impl MockEventHandler {
    pub fn new() -> Self {
        Self {
            events: VecDeque::new(),
            should_fail: false,
            default_timeout: Duration::from_millis(100),
        }
    }

    /// Add an event to the mock queue
    pub fn add_event(&mut self, event: Event) {
        self.events.push_back(event);
    }

    /// Add multiple events
    pub fn add_events(&mut self, events: Vec<Event>) {
        for event in events {
            self.events.push_back(event);
        }
    }

    /// Set failure mode for testing error handling
    pub fn set_should_fail(&mut self, should_fail: bool) {
        self.should_fail = should_fail;
    }

    /// Clear all queued events
    pub fn clear_events(&mut self) {
        self.events.clear();
    }
}

impl EventHandler for MockEventHandler {
    fn poll_event(&mut self, _timeout: Duration) -> Result<Option<Event>> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock poll_event failed".to_string()));
        }
        Ok(self.events.pop_front())
    }

    fn wait_for_key(&mut self) -> Result<Event> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock wait_for_key failed".to_string()));
        }

        // Return first available event or a default escape key
        Ok(self.events.pop_front().unwrap_or(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        ))
    }

    fn has_events(&self) -> Result<bool> {
        if self.should_fail {
            return Err(crate::Error::Training("Mock has_events failed".to_string()));
        }
        Ok(!self.events.is_empty())
    }
}

/// Mock statistics tracker for testing
pub struct MockStatisticsTracker {
    /// Current session statistics
    pub stats: SessionStats,
    /// Whether the session is active
    pub session_active: bool,
    /// Session start time
    pub session_start: Option<Instant>,
}

impl MockStatisticsTracker {
    pub fn new() -> Self {
        Self {
            stats: SessionStats::default(),
            session_active: false,
            session_start: None,
        }
    }

    /// Set mock statistics for testing
    pub fn set_stats(&mut self, stats: SessionStats) {
        self.stats = stats;
    }
}

impl StatisticsTracker for MockStatisticsTracker {
    fn start_session(&mut self) {
        self.session_active = true;
        self.session_start = Some(Instant::now());
        self.stats = SessionStats::default();
    }

    fn record_correct(&mut self) {
        if self.session_active {
            self.stats.correct_chars += 1;
            self.stats.total_chars += 1;
            self.stats.update_calculations();
        }
    }

    fn record_error(&mut self) {
        if self.session_active {
            self.stats.errors += 1;
            self.stats.total_chars += 1;
            self.stats.update_calculations();
        }
    }

    fn record_correction(&mut self) {
        if self.session_active {
            self.stats.corrections += 1;
        }
    }

    fn current_stats(&self) -> SessionStats {
        let mut stats = self.stats.clone();
        if let Some(start) = self.session_start {
            stats.duration = start.elapsed();
            stats.update_calculations();
        }
        stats
    }

    fn reset(&mut self) {
        self.stats = SessionStats::default();
        self.session_active = false;
        self.session_start = None;
    }

    fn session_duration(&self) -> Duration {
        self.session_start.map_or(Duration::ZERO, |start| start.elapsed())
    }
}

/// Test assertion helpers for UI testing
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

    /// Assert that buffer does not contain specific text
    pub fn assert_buffer_not_contains(context: &UiTestContext, text: &str) {
        let content = context.buffer_content();
        assert!(
            !content.contains(text),
            "Buffer contains unexpected text '{}'. Buffer content: '{}'",
            text,
            content
        );
    }

    /// Assert that display manager received specific message
    pub fn assert_message_displayed(manager: &MockDisplayManager, message: &str, msg_type: MessageType) {
        let found = manager.messages.iter().any(|(msg, t)| msg == message && *t == msg_type);
        assert!(
            found,
            "Expected message '{}' of type {:?} not found. Messages: {:?}",
            message,
            msg_type,
            manager.messages
        );
    }

    /// Assert statistics are within expected ranges
    pub fn assert_stats_in_range(stats: &SessionStats, min_wpm: f64, max_wpm: f64, min_accuracy: f64) {
        assert!(
            stats.net_wpm >= min_wpm && stats.net_wpm <= max_wpm,
            "WPM {} not in range [{}, {}]",
            stats.net_wpm,
            min_wpm,
            max_wpm
        );
        assert!(
            stats.accuracy >= min_accuracy,
            "Accuracy {} below minimum {}",
            stats.accuracy,
            min_accuracy
        );
    }

    /// Assert that cell at coordinates has expected character
    pub fn assert_cell_char(context: &UiTestContext, x: u16, y: u16, expected_char: char) {
        if let Some(cell) = context.buffer_at(x, y) {
            assert_eq!(
                cell.symbol(),
                expected_char.to_string(),
                "Cell at ({}, {}) has '{}', expected '{}'",
                x, y, cell.symbol(), expected_char
            );
        } else {
            panic!("Cell at ({}, {}) is out of bounds", x, y);
        }
    }

    /// Assert that area is properly styled
    pub fn assert_area_styled(context: &UiTestContext, area: Rect) {
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                if let Some(cell) = context.buffer_at(x, y) {
                    assert!(
                        cell.style() != ratatui::style::Style::default(),
                        "Cell at ({}, {}) has no styling applied",
                        x, y
                    );
                }
            }
        }
    }
}

/// Test fixture builder for common test scenarios
pub struct TestFixtureBuilder {
    context: UiTestContext,
}

impl TestFixtureBuilder {
    pub fn new() -> Self {
        Self {
            context: UiTestContext::standard(),
        }
    }

    /// Set custom terminal dimensions
    pub fn with_dimensions(mut self, width: u16, height: u16) -> Self {
        self.context = UiTestContext::new(width, height);
        self
    }

    /// Set custom theme
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.context.theme = theme;
        self
    }

    /// Add typing simulation
    pub fn with_typing(mut self, text: &str) -> Self {
        self.context.type_string(text);
        self
    }

    /// Add specific events
    pub fn with_events(mut self, events: Vec<Event>) -> Self {
        self.context.add_events(events);
        self
    }

    /// Build the test context
    pub fn build(self) -> UiTestContext {
        self.context
    }
}

/// Integration test runner for UI components
pub struct UiIntegrationTest {
    name: String,
    setup: Box<dyn FnOnce() -> UiTestContext>,
    test_fn: Box<dyn FnOnce(UiTestContext)>,
}

impl UiIntegrationTest {
    pub fn new<F, T>(name: &str, setup: F, test_fn: T) -> Self
    where
        F: FnOnce() -> UiTestContext + 'static,
        T: FnOnce(UiTestContext) + 'static,
    {
        Self {
            name: name.to_string(),
            setup: Box::new(setup),
            test_fn: Box::new(test_fn),
        }
    }

    pub fn run(self) {
        println!("Running integration test: {}", self.name);
        let context = (self.setup)();
        (self.test_fn)(context);
        println!("✓ Test '{}' passed", self.name);
    }
}

/// Macro for creating UI component tests
#[macro_export]
macro_rules! ui_test {
    ($name:ident, $setup:expr, $test:expr) => {
        #[test]
        fn $name() {
            let context = $setup;
            $test(context);
        }
    };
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
        manager.show_error("Test error").unwrap();

        assert_eq!(manager.messages.len(), 2);
        assert_eq!(manager.last_message_of_type(MessageType::Info), Some(&"Test message".to_string()));
        assert_eq!(manager.last_message_of_type(MessageType::Error), Some(&"Test error".to_string()));
    }

    #[test]
    fn test_mock_event_handler() {
        let mut handler = MockEventHandler::new();

        handler.add_event(Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE)));

        assert!(handler.has_events().unwrap());
        let event = handler.poll_event(Duration::from_millis(100)).unwrap();
        assert!(event.is_some());
        assert!(!handler.has_events().unwrap());
    }

    #[test]
    fn test_mock_statistics_tracker() {
        let mut tracker = MockStatisticsTracker::new();

        tracker.start_session();
        tracker.record_correct();
        tracker.record_correct();
        tracker.record_error();

        let stats = tracker.current_stats();
        assert_eq!(stats.correct_chars, 2);
        assert_eq!(stats.total_chars, 3);
        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn test_fixture_builder() {
        let context = TestFixtureBuilder::new()
            .with_dimensions(100, 30)
            .with_typing("hello world")
            .build();

        assert_eq!(context.backend.size().width, 100);
        assert_eq!(context.backend.size().height, 30);
        assert_eq!(context.event_queue.len(), 11); // "hello world".len()
    }

    #[test]
    fn test_ui_assertions() {
        let mut context = UiTestContext::new(10, 5);

        // Simulate some buffer content
        context.terminal.draw(|frame| {
            let paragraph = ratatui::widgets::Paragraph::new("Test");
            ratatui::widgets::Widget::render(paragraph, frame.size(), frame.buffer_mut());
        }).unwrap();

        UiAssertions::assert_buffer_contains(&context, "Test");
    }

    ui_test!(test_macro_usage, {
        UiTestContext::standard()
    }, |context| {
        assert!(context.event_queue.is_empty());
    });
}
