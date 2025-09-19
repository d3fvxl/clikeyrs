//! User interface module for the keyboard trainer
//!
//! This module provides a clean interface for UI implementations and exports
//! the terminal-based implementation using a modular, SOLID-compliant architecture.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::Result;

pub mod terminal;

pub use terminal::TerminalTrainer;

/// Trait for UI implementations
///
/// This trait defines the interface that all UI implementations must follow,
/// allowing for different UI backends (terminal, web, desktop, etc.) while
/// maintaining a consistent API.
pub trait Trainer {
    /// Run a complete training session
    ///
    /// This is the main method that orchestrates an entire training session,
    /// handling user input, displaying content, tracking progress, and
    /// returning a summary of the session results.
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary>;

    /// Display a message to the user
    ///
    /// Shows an informational message to the user. The implementation
    /// should handle proper formatting and display duration.
    fn show_message(&mut self, message: &str) -> Result<()>;

    /// Display an error message
    ///
    /// Shows an error message to the user with appropriate visual styling
    /// to indicate that this is an error condition.
    fn show_error(&mut self, error: &str) -> Result<()>;

    /// Clear the display
    ///
    /// Clears the current display content. This should restore the display
    /// to a clean state for new content.
    fn clear(&mut self) -> Result<()>;
}
