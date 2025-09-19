//! Input handler for keyboard events and user input
//!
//! Handles keyboard input processing, event filtering, and provides
//! a clean interface for different types of input events.

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
};
use std::io;
use std::time::Duration;

/// Types of input events we care about
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// Character input (includes uppercase/lowercase)
    Character(char),
    /// User wants to exit (Ctrl+C)
    Exit,
    /// User wants to pause/cancel current action (Escape)
    Cancel,
    /// Backspace key
    Backspace,
    /// No input available
    None,
}

/// Input handler for processing keyboard events
pub struct InputHandler {
    /// Polling timeout in milliseconds
    poll_timeout: Duration,
}

impl InputHandler {
    /// Create a new input handler
    pub fn new() -> Self {
        Self {
            poll_timeout: Duration::from_millis(50),
        }
    }

    /// Create input handler with custom polling timeout
    pub fn with_timeout(timeout_ms: u64) -> Self {
        Self {
            poll_timeout: Duration::from_millis(timeout_ms),
        }
    }

    /// Poll for next input event
    pub fn poll_input(&self) -> io::Result<InputEvent> {
        if event::poll(self.poll_timeout)? {
            match event::read()? {
                Event::Key(key_event) => Ok(self.process_key_event(key_event)),
                _ => Ok(InputEvent::None), // Ignore non-keyboard events
            }
        } else {
            Ok(InputEvent::None) // No input available
        }
    }

    /// Wait for any key press (blocking)
    pub fn wait_for_any_key(&self) -> io::Result<InputEvent> {
        loop {
            match event::read()? {
                Event::Key(key_event) => {
                    let input_event = self.process_key_event(key_event);
                    // Return any meaningful input
                    if !matches!(input_event, InputEvent::None) {
                        return Ok(input_event);
                    }
                }
                _ => continue, // Ignore non-keyboard events
            }
        }
    }

    /// Process a keyboard event into our input event type
    fn process_key_event(&self, key_event: KeyEvent) -> InputEvent {
        match key_event {
            // Handle regular characters (both with and without shift)
            KeyEvent {
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::NONE,
                ..
            } => InputEvent::Character(c),

            // Handle characters with Shift modifier (capitals, symbols)
            KeyEvent {
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::SHIFT,
                ..
            } => InputEvent::Character(c),

            // Handle Ctrl+C for exit
            KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                ..
            } => InputEvent::Exit,

            // Handle Escape for cancel/pause
            KeyEvent {
                code: KeyCode::Esc, ..
            } => InputEvent::Cancel,

            // Handle Backspace
            KeyEvent {
                code: KeyCode::Backspace,
                ..
            } => InputEvent::Backspace,

            // Ignore other key combinations
            _ => InputEvent::None,
        }
    }

    /// Check if there's input available without consuming it
    pub fn has_input(&self) -> io::Result<bool> {
        event::poll(Duration::from_millis(0))
    }

    /// Set polling timeout
    pub fn set_timeout(&mut self, timeout_ms: u64) {
        self.poll_timeout = Duration::from_millis(timeout_ms);
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of processing user input during typing
#[derive(Debug, Clone)]
pub struct TypingInput {
    pub character: char,
    pub is_correct: bool,
    pub position: usize,
}

/// Helper for processing typing input
pub struct TypingProcessor {
    expected_chars: Vec<char>,
    current_position: usize,
}

impl TypingProcessor {
    /// Create a new typing processor for the given text
    pub fn new(text: &str) -> Self {
        Self {
            expected_chars: text.chars().collect(),
            current_position: 0,
        }
    }

    /// Process a character input and return typing result
    pub fn process_char(&mut self, input_char: char) -> Option<TypingInput> {
        if self.current_position >= self.expected_chars.len() {
            return None; // Already finished
        }

        let expected_char = self.expected_chars[self.current_position];
        let is_correct = input_char == expected_char;
        let position = self.current_position;

        self.current_position += 1;

        Some(TypingInput {
            character: input_char,
            is_correct,
            position,
        })
    }

    /// Get current typing position
    pub fn position(&self) -> usize {
        self.current_position
    }

    /// Check if typing is complete
    pub fn is_complete(&self) -> bool {
        self.current_position >= self.expected_chars.len()
    }

    /// Get completion percentage
    pub fn completion_percentage(&self) -> f32 {
        if self.expected_chars.is_empty() {
            100.0
        } else {
            (self.current_position as f32 / self.expected_chars.len() as f32) * 100.0
        }
    }

    /// Reset to beginning
    pub fn reset(&mut self) {
        self.current_position = 0;
    }

    /// Get expected character at current position
    pub fn current_expected_char(&self) -> Option<char> {
        self.expected_chars.get(self.current_position).copied()
    }

    /// Get total character count
    pub fn total_chars(&self) -> usize {
        self.expected_chars.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typing_processor() {
        let mut processor = TypingProcessor::new("hello");

        // Test correct input
        let result = processor.process_char('h').unwrap();
        assert_eq!(result.character, 'h');
        assert!(result.is_correct);
        assert_eq!(result.position, 0);

        // Test incorrect input
        let result = processor.process_char('x').unwrap();
        assert_eq!(result.character, 'x');
        assert!(!result.is_correct);
        assert_eq!(result.position, 1);

        assert_eq!(processor.position(), 2);
        assert!(!processor.is_complete());
    }

    #[test]
    fn test_completion() {
        let mut processor = TypingProcessor::new("hi");
        processor.process_char('h');
        processor.process_char('i');

        assert!(processor.is_complete());
        assert_eq!(processor.completion_percentage(), 100.0);
    }
}
