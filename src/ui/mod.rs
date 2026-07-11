//! Simplified UI system for the keyboard trainer
//!
//! This module provides a clean, maintainable UI system built on ratatui
//! with proper separation of concerns and theming support following
//! SOLID principles without over-engineering.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::Result;
use std::fmt;

// Core modules
pub mod terminal;
pub mod theme;
pub mod traits;
pub mod widgets;

// Re-export main types
pub use terminal::ModernTerminalTrainer;
pub use theme::{Theme, ThemeProvider};
pub use traits::{DisplayManager, EventHandler, SessionStats, SessionTrainer, StatisticsTracker};

/// Error types for UI operations
#[derive(Debug, Clone)]
pub enum UiError {
    /// Terminal initialization failed
    TerminalInitialization(String),
    /// Terminal cleanup failed
    TerminalCleanup(String),
    /// Rendering operation failed
    RenderingFailed(String),
    /// Theme error
    ThemeError(String),
    /// Widget error
    WidgetError(String),
    /// Event handling failed
    EventHandlingError(String),
    /// Generic UI operation failed
    General(String),
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UiError::TerminalInitialization(msg) => {
                write!(f, "Terminal initialization failed: {}", msg)
            }
            UiError::TerminalCleanup(msg) => write!(f, "Terminal cleanup failed: {}", msg),
            UiError::RenderingFailed(msg) => write!(f, "Rendering failed: {}", msg),
            UiError::ThemeError(msg) => write!(f, "Theme error: {}", msg),
            UiError::WidgetError(msg) => write!(f, "Widget error: {}", msg),
            UiError::EventHandlingError(msg) => write!(f, "Event handling error: {}", msg),
            UiError::General(msg) => write!(f, "UI error: {}", msg),
        }
    }
}

impl std::error::Error for UiError {}

/// Result type for UI operations
pub type UiResult<T> = std::result::Result<T, UiError>;

/// Legacy trainer trait for backward compatibility
///
/// This trait maintains the original interface while the system transitions
/// to the new modular architecture.
pub trait Trainer {
    /// Run a complete training session
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary>;

    /// Display a message to the user
    fn show_message(&mut self, message: &str) -> Result<()>;

    /// Display an error message
    fn show_error(&mut self, error: &str) -> Result<()>;

    /// Clear the display
    fn clear(&mut self) -> Result<()>;
}

/// Factory for creating UI components
pub struct UiFactory;

impl UiFactory {
    /// Create a modern terminal trainer with default configuration
    pub fn create_terminal_trainer() -> Result<ModernTerminalTrainer> {
        ModernTerminalTrainer::new()
    }

    /// Create a terminal trainer with custom theme
    pub fn create_terminal_trainer_with_theme(theme: Theme) -> Result<ModernTerminalTrainer> {
        ModernTerminalTrainer::with_theme(theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_error_display_terminal_initialization() {
        let error = UiError::TerminalInitialization("no tty".to_string());
        assert_eq!(error.to_string(), "Terminal initialization failed: no tty");
    }

    #[test]
    fn test_ui_error_display_terminal_cleanup() {
        let error = UiError::TerminalCleanup("raw mode".to_string());
        assert_eq!(error.to_string(), "Terminal cleanup failed: raw mode");
    }

    #[test]
    fn test_ui_error_display_rendering_failed() {
        let error = UiError::RenderingFailed("buffer".to_string());
        assert_eq!(error.to_string(), "Rendering failed: buffer");
    }

    #[test]
    fn test_ui_error_display_theme_error() {
        let error = UiError::ThemeError("bad color".to_string());
        assert_eq!(error.to_string(), "Theme error: bad color");
    }

    #[test]
    fn test_ui_error_display_widget_error() {
        let error = UiError::WidgetError("too small".to_string());
        assert_eq!(error.to_string(), "Widget error: too small");
    }

    #[test]
    fn test_ui_error_display_event_handling_error() {
        let error = UiError::EventHandlingError("poll failed".to_string());
        assert_eq!(error.to_string(), "Event handling error: poll failed");
    }

    #[test]
    fn test_ui_error_display_general() {
        let error = UiError::General("something".to_string());
        assert_eq!(error.to_string(), "UI error: something");
    }

    #[test]
    fn test_ui_error_implements_error_trait() {
        let error = UiError::General("boxed".to_string());
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert!(boxed.source().is_none());
        assert_eq!(boxed.to_string(), "UI error: boxed");
    }

    #[test]
    fn test_ui_error_clone_and_debug() {
        let error = UiError::ThemeError("clone me".to_string());
        let cloned = error.clone();
        assert_eq!(format!("{:?}", error), format!("{:?}", cloned));
    }

    #[test]
    fn test_ui_result_alias() {
        let ok: UiResult<u8> = Ok(42);
        assert!(matches!(ok, Ok(42)));

        let err: UiResult<u8> = Err(UiError::RenderingFailed("oops".to_string()));
        assert!(err.is_err());
    }

    #[test]
    fn test_ui_factory_creates_terminal_trainer() {
        // Construction is lazy: the terminal is not initialized until a
        // session runs, so this is safe in headless environments.
        let trainer = UiFactory::create_terminal_trainer();
        assert!(trainer.is_ok());
    }

    #[test]
    fn test_ui_factory_creates_terminal_trainer_with_theme() {
        let trainer = UiFactory::create_terminal_trainer_with_theme(Theme::default());
        assert!(trainer.is_ok());
    }

    #[test]
    fn test_legacy_trainer_trait_object() {
        struct MockTrainer {
            messages: Vec<String>,
            errors: Vec<String>,
            cleared: bool,
        }

        impl Trainer for MockTrainer {
            fn run_session(&mut self, _session: &mut TrainingSession) -> Result<SessionSummary> {
                Err(crate::Error::Training("not supported in mock".to_string()))
            }

            fn show_message(&mut self, message: &str) -> Result<()> {
                self.messages.push(message.to_string());
                Ok(())
            }

            fn show_error(&mut self, error: &str) -> Result<()> {
                self.errors.push(error.to_string());
                Ok(())
            }

            fn clear(&mut self) -> Result<()> {
                self.cleared = true;
                Ok(())
            }
        }

        let mut mock = MockTrainer {
            messages: Vec::new(),
            errors: Vec::new(),
            cleared: false,
        };

        let trainer: &mut dyn Trainer = &mut mock;
        trainer.show_message("hello").unwrap();
        trainer.show_error("bad").unwrap();
        trainer.clear().unwrap();

        assert_eq!(mock.messages, vec!["hello".to_string()]);
        assert_eq!(mock.errors, vec!["bad".to_string()]);
        assert!(mock.cleared);
    }
}
