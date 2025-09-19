//! Simplified UI system for the keyboard trainer
//!
//! This module provides a clean, maintainable UI system built on ratatui
//! with proper separation of concerns and theming support following
//! SOLID principles without over-engineering.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::Result;
use std::fmt;

// Core modules
pub mod theme;
pub mod traits;
pub mod widgets;
pub mod terminal;

// Re-export main types
pub use terminal::ModernTerminalTrainer;
pub use theme::{Theme, ThemeProvider};
pub use traits::{DisplayManager, EventHandler, SessionTrainer, StatisticsTracker, SessionStats};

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
            UiError::TerminalInitialization(msg) => write!(f, "Terminal initialization failed: {}", msg),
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
