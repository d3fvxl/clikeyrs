//! Modern UI system for the keyboard trainer
//!
//! This module provides a comprehensive, modernized UI system built on ratatui
//! with proper separation of concerns, theming support, and extensible architecture
//! following SOLID principles.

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
pub use traits::*;

/// Comprehensive error types for UI operations
#[derive(Debug, Clone)]
pub enum UiError {
    /// Terminal initialization failed
    TerminalInitialization(String),
    /// Terminal cleanup failed
    TerminalCleanup(String),
    /// Rendering operation failed
    RenderingFailed(String),
    /// Theme loading or application failed
    ThemeError(String),
    /// Widget operation failed
    WidgetError(String),
    /// Layout calculation failed
    LayoutError(String),
    /// Event handling failed
    EventHandlingError(String),
    /// Resource allocation failed
    ResourceAllocation(String),
    /// Configuration error
    ConfigurationError(String),
    /// Invalid state transition
    InvalidState(String),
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
            UiError::LayoutError(msg) => write!(f, "Layout error: {}", msg),
            UiError::EventHandlingError(msg) => write!(f, "Event handling error: {}", msg),
            UiError::ResourceAllocation(msg) => write!(f, "Resource allocation failed: {}", msg),
            UiError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
            UiError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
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

// ModernTrainer trait is now defined in traits.rs and re-exported
pub use traits::ModernTrainer;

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
