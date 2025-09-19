//! Modern UI system for the keyboard trainer
//!
//! This module provides a comprehensive, modernized UI system built on ratatui
//! with proper separation of concerns, theming support, and extensible architecture
//! following SOLID principles.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::Result;

// Core modules
pub mod theme;
pub mod traits;
pub mod widgets;
pub mod terminal;

// Re-export main types
pub use terminal::ModernTerminalTrainer;
pub use theme::{Theme, ThemeProvider};
pub use traits::*;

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
