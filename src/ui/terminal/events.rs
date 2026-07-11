//! Event handler for processing keyboard and terminal events
//!
//! Provides centralized event processing with proper abstraction
//! for different types of input events and application responses.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

/// Event handler for processing terminal events
#[derive(Debug)]
pub struct EventHandler {
    /// Polling timeout for events
    poll_timeout: Duration,
}

/// Processed input events for the application
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// Character input
    Character(char),
    /// Backspace key
    Backspace,
    /// Enter key
    Enter,
    /// Escape key
    Escape,
    /// Tab key
    Tab,
    /// Arrow keys
    Up,
    Down,
    Left,
    Right,
    /// Function keys
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    /// Control combinations
    CtrlC,
    CtrlS,
    CtrlZ,
    CtrlY,
    /// Application commands
    Quit,
    Pause,
    Resume,
    Help,
    Settings,
    /// No event or ignored event
    None,
}

impl EventHandler {
    /// Create a new event handler
    pub fn new() -> Self {
        Self {
            poll_timeout: Duration::from_millis(50),
        }
    }

    /// Create event handler with custom timeout
    pub fn with_timeout(timeout: Duration) -> Self {
        Self {
            poll_timeout: timeout,
        }
    }

    /// Poll for the next input event
    pub fn poll_event(&self) -> Result<Option<InputEvent>, std::io::Error> {
        if event::poll(self.poll_timeout)? {
            let event = event::read()?;
            Ok(Some(self.process_event(event)))
        } else {
            Ok(None)
        }
    }

    /// Wait for the next input event (blocking)
    pub fn wait_for_event(&self) -> Result<InputEvent, std::io::Error> {
        let event = event::read()?;
        Ok(self.process_event(event))
    }

    /// Check if events are available
    pub fn has_events(&self) -> Result<bool, std::io::Error> {
        event::poll(Duration::from_millis(0))
    }

    /// Set polling timeout
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.poll_timeout = timeout;
    }

    /// Process raw terminal event into application event
    fn process_event(&self, event: Event) -> InputEvent {
        match event {
            Event::Key(key_event) => self.process_key_event(key_event),
            Event::Mouse(_) => InputEvent::None, // Mouse events ignored for now
            Event::Resize(_, _) => InputEvent::None, // Resize handled elsewhere
            _ => InputEvent::None,
        }
    }

    /// Process keyboard events
    fn process_key_event(&self, key_event: KeyEvent) -> InputEvent {
        match key_event {
            // Special character commands first (before general character handling)
            KeyEvent {
                code: KeyCode::Char('q'),
                modifiers: KeyModifiers::NONE,
                ..
            } => InputEvent::Quit,

            KeyEvent {
                code: KeyCode::Char('p'),
                modifiers: KeyModifiers::NONE,
                ..
            } => InputEvent::Pause,

            KeyEvent {
                code: KeyCode::Char('r'),
                modifiers: KeyModifiers::NONE,
                ..
            } => InputEvent::Resume,

            KeyEvent {
                code: KeyCode::Char('h'),
                modifiers: KeyModifiers::NONE,
                ..
            } => InputEvent::Help,

            KeyEvent {
                code: KeyCode::Char('?'),
                modifiers: KeyModifiers::NONE | KeyModifiers::SHIFT,
                ..
            } => InputEvent::Help,

            // Character input (including shifted characters, but excluding special commands)
            KeyEvent {
                code: KeyCode::Char(ch),
                modifiers: KeyModifiers::NONE | KeyModifiers::SHIFT,
                ..
            } => InputEvent::Character(ch),

            // Special keys
            KeyEvent {
                code: KeyCode::Backspace,
                ..
            } => InputEvent::Backspace,

            KeyEvent {
                code: KeyCode::Enter,
                ..
            } => InputEvent::Enter,

            KeyEvent {
                code: KeyCode::Esc, ..
            } => InputEvent::Escape,

            KeyEvent {
                code: KeyCode::Tab, ..
            } => InputEvent::Tab,

            // Arrow keys
            KeyEvent {
                code: KeyCode::Up, ..
            } => InputEvent::Up,

            KeyEvent {
                code: KeyCode::Down,
                ..
            } => InputEvent::Down,

            KeyEvent {
                code: KeyCode::Left,
                ..
            } => InputEvent::Left,

            KeyEvent {
                code: KeyCode::Right,
                ..
            } => InputEvent::Right,

            // Function keys
            KeyEvent {
                code: KeyCode::F(1),
                ..
            } => InputEvent::F1,

            KeyEvent {
                code: KeyCode::F(2),
                ..
            } => InputEvent::F2,

            KeyEvent {
                code: KeyCode::F(3),
                ..
            } => InputEvent::F3,

            KeyEvent {
                code: KeyCode::F(4),
                ..
            } => InputEvent::F4,

            KeyEvent {
                code: KeyCode::F(5),
                ..
            } => InputEvent::F5,

            KeyEvent {
                code: KeyCode::F(6),
                ..
            } => InputEvent::F6,

            KeyEvent {
                code: KeyCode::F(7),
                ..
            } => InputEvent::F7,

            KeyEvent {
                code: KeyCode::F(8),
                ..
            } => InputEvent::F8,

            KeyEvent {
                code: KeyCode::F(9),
                ..
            } => InputEvent::F9,

            KeyEvent {
                code: KeyCode::F(10),
                ..
            } => InputEvent::F10,

            KeyEvent {
                code: KeyCode::F(11),
                ..
            } => InputEvent::F11,

            KeyEvent {
                code: KeyCode::F(12),
                ..
            } => InputEvent::F12,

            // Control key combinations
            KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                ..
            } => InputEvent::CtrlC,

            KeyEvent {
                code: KeyCode::Char('s'),
                modifiers: KeyModifiers::CONTROL,
                ..
            } => InputEvent::CtrlS,

            KeyEvent {
                code: KeyCode::Char('z'),
                modifiers: KeyModifiers::CONTROL,
                ..
            } => InputEvent::CtrlZ,

            KeyEvent {
                code: KeyCode::Char('y'),
                modifiers: KeyModifiers::CONTROL,
                ..
            } => InputEvent::CtrlY,

            // Application-specific key mappings

            // Ignore other key combinations
            _ => InputEvent::None,
        }
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Event processing statistics
#[derive(Debug, Clone, Default)]
pub struct EventStats {
    pub total_events: usize,
    pub character_events: usize,
    pub control_events: usize,
    pub ignored_events: usize,
}

impl EventStats {
    /// Record an event
    pub fn record_event(&mut self, event: &InputEvent) {
        self.total_events += 1;
        match event {
            InputEvent::Character(_) => self.character_events += 1,
            InputEvent::CtrlC | InputEvent::CtrlS | InputEvent::CtrlZ | InputEvent::CtrlY => {
                self.control_events += 1
            }
            InputEvent::None => self.ignored_events += 1,
            _ => {} // Other events
        }
    }

    /// Get character input rate
    pub fn character_rate(&self) -> f64 {
        if self.total_events > 0 {
            self.character_events as f64 / self.total_events as f64
        } else {
            0.0
        }
    }

    /// Reset statistics
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_handler_creation() {
        let handler = EventHandler::new();
        assert_eq!(handler.poll_timeout, Duration::from_millis(50));

        let custom_handler = EventHandler::with_timeout(Duration::from_millis(100));
        assert_eq!(custom_handler.poll_timeout, Duration::from_millis(100));
    }

    #[test]
    fn test_key_event_processing() {
        let handler = EventHandler::new();

        // Test character processing
        let char_event = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        assert_eq!(
            handler.process_key_event(char_event),
            InputEvent::Character('a')
        );

        // Test shifted character
        let shift_char_event = KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT);
        assert_eq!(
            handler.process_key_event(shift_char_event),
            InputEvent::Character('A')
        );

        // Test special keys
        let esc_event = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(esc_event), InputEvent::Escape);

        let enter_event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(enter_event), InputEvent::Enter);

        // Test control combinations
        let ctrl_c_event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(handler.process_key_event(ctrl_c_event), InputEvent::CtrlC);

        // Test function keys
        let f1_event = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(f1_event), InputEvent::F1);

        // Test arrow keys
        let up_event = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(up_event), InputEvent::Up);
    }

    #[test]
    fn test_timeout_setting() {
        let mut handler = EventHandler::new();
        handler.set_timeout(Duration::from_millis(200));
        assert_eq!(handler.poll_timeout, Duration::from_millis(200));
    }

    #[test]
    fn test_event_stats() {
        let mut stats = EventStats::default();

        stats.record_event(&InputEvent::Character('a'));
        stats.record_event(&InputEvent::Character('b'));
        stats.record_event(&InputEvent::CtrlC);
        stats.record_event(&InputEvent::None);

        assert_eq!(stats.total_events, 4);
        assert_eq!(stats.character_events, 2);
        assert_eq!(stats.control_events, 1);
        assert_eq!(stats.ignored_events, 1);
        assert_eq!(stats.character_rate(), 0.5);

        stats.reset();
        assert_eq!(stats.total_events, 0);
    }

    #[test]
    fn test_input_event_equality() {
        assert_eq!(InputEvent::Character('a'), InputEvent::Character('a'));
        assert_ne!(InputEvent::Character('a'), InputEvent::Character('b'));
        assert_eq!(InputEvent::Escape, InputEvent::Escape);
        assert_ne!(InputEvent::Escape, InputEvent::Enter);
    }

    #[test]
    fn test_default_event_handler() {
        let handler = EventHandler::default();
        assert_eq!(handler.poll_timeout, Duration::from_millis(50));
    }

    #[test]
    fn test_application_command_keys() {
        let handler = EventHandler::new();

        let cases = [
            ('q', InputEvent::Quit),
            ('p', InputEvent::Pause),
            ('r', InputEvent::Resume),
            ('h', InputEvent::Help),
            ('?', InputEvent::Help),
        ];

        for (ch, expected) in cases {
            let event = KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE);
            assert_eq!(handler.process_key_event(event), expected);
        }

        // '?' also maps to Help when shifted
        let shifted_question = KeyEvent::new(KeyCode::Char('?'), KeyModifiers::SHIFT);
        assert_eq!(
            handler.process_key_event(shifted_question),
            InputEvent::Help
        );
    }

    #[test]
    fn test_special_keys() {
        let handler = EventHandler::new();

        let backspace = KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(backspace), InputEvent::Backspace);

        let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(tab), InputEvent::Tab);
    }

    #[test]
    fn test_all_arrow_keys() {
        let handler = EventHandler::new();

        let cases = [
            (KeyCode::Up, InputEvent::Up),
            (KeyCode::Down, InputEvent::Down),
            (KeyCode::Left, InputEvent::Left),
            (KeyCode::Right, InputEvent::Right),
        ];

        for (code, expected) in cases {
            let event = KeyEvent::new(code, KeyModifiers::NONE);
            assert_eq!(handler.process_key_event(event), expected);
        }
    }

    #[test]
    fn test_all_function_keys() {
        let handler = EventHandler::new();

        let cases = [
            (1, InputEvent::F1),
            (2, InputEvent::F2),
            (3, InputEvent::F3),
            (4, InputEvent::F4),
            (5, InputEvent::F5),
            (6, InputEvent::F6),
            (7, InputEvent::F7),
            (8, InputEvent::F8),
            (9, InputEvent::F9),
            (10, InputEvent::F10),
            (11, InputEvent::F11),
            (12, InputEvent::F12),
        ];

        for (number, expected) in cases {
            let event = KeyEvent::new(KeyCode::F(number), KeyModifiers::NONE);
            assert_eq!(handler.process_key_event(event), expected);
        }
    }

    #[test]
    fn test_all_control_combinations() {
        let handler = EventHandler::new();

        let cases = [
            ('c', InputEvent::CtrlC),
            ('s', InputEvent::CtrlS),
            ('z', InputEvent::CtrlZ),
            ('y', InputEvent::CtrlY),
        ];

        for (ch, expected) in cases {
            let event = KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL);
            assert_eq!(handler.process_key_event(event), expected);
        }
    }

    #[test]
    fn test_ignored_key_combinations() {
        let handler = EventHandler::new();

        // Unmapped control combination
        let ctrl_x = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL);
        assert_eq!(handler.process_key_event(ctrl_x), InputEvent::None);

        // Alt-modified character
        let alt_a = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::ALT);
        assert_eq!(handler.process_key_event(alt_a), InputEvent::None);

        // Unmapped navigation keys
        let home = KeyEvent::new(KeyCode::Home, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(home), InputEvent::None);

        let page_up = KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE);
        assert_eq!(handler.process_key_event(page_up), InputEvent::None);
    }

    #[test]
    fn test_process_event_variants() {
        let handler = EventHandler::new();

        // Key events are forwarded to key processing
        let key_event = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(handler.process_event(key_event), InputEvent::Enter);

        // Mouse events are ignored
        let mouse_event = Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Moved,
            column: 1,
            row: 1,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(handler.process_event(mouse_event), InputEvent::None);

        // Resize events are handled elsewhere
        assert_eq!(
            handler.process_event(Event::Resize(80, 24)),
            InputEvent::None
        );

        // Other terminal events are ignored
        assert_eq!(handler.process_event(Event::FocusGained), InputEvent::None);
    }

    #[test]
    fn test_event_stats_other_events_and_empty_rate() {
        let mut stats = EventStats::default();
        assert_eq!(stats.character_rate(), 0.0);

        // Non-character, non-control events hit the catch-all arm
        stats.record_event(&InputEvent::Enter);
        stats.record_event(&InputEvent::Escape);
        stats.record_event(&InputEvent::CtrlS);
        stats.record_event(&InputEvent::CtrlZ);
        stats.record_event(&InputEvent::CtrlY);

        assert_eq!(stats.total_events, 5);
        assert_eq!(stats.character_events, 0);
        assert_eq!(stats.control_events, 3);
        assert_eq!(stats.ignored_events, 0);
        assert_eq!(stats.character_rate(), 0.0);
    }
}
