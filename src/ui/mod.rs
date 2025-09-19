//! User interface module for the keyboard trainer

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::Result;

pub mod terminal;

pub use terminal::TerminalTrainer;

/// Trait for UI implementations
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
