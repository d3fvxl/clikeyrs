//! Terminal UI module - orchestrates all terminal-based UI components
//!
//! This module brings together all the terminal UI components following SOLID principles:
//! - TerminalManager: Raw terminal operations
//! - InputHandler: Keyboard input processing
//! - TextRenderer: Colored text rendering
//! - DisplayManager: Screen layout and content positioning
//! - SessionController: Training session orchestration
//! - StatisticsTracker: Real-time statistics calculation

pub mod display;
pub mod input;
pub mod manager;
pub mod renderer;
pub mod session;
pub mod stats;

use crate::config::UiConfig;
use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::Trainer;
use crate::Result;

// SessionController is imported in the pub use below

/// Terminal-based trainer implementation using modular architecture
pub struct TerminalTrainer {
    controller: session::SessionController,
    config: UiConfig,
}

impl TerminalTrainer {
    /// Create a new terminal trainer
    pub fn new(config: UiConfig) -> Self {
        Self {
            controller: session::SessionController::new(),
            config,
        }
    }

    /// Initialize the trainer (setup terminal)
    pub fn initialize(&mut self) -> Result<()> {
        self.controller
            .initialize()
            .map_err(|e| crate::Error::Training(format!("Failed to initialize terminal: {}", e)))
    }

    /// Check if terminal is properly sized for training
    pub fn check_terminal_size(&self) -> Result<()> {
        let (width, height) = self.controller
            .terminal_size()
            .map_err(|e| crate::Error::Training(format!("Failed to get terminal size: {}", e)))?;

        if width < 40 || height < 10 {
            return Err(crate::Error::Training(format!(
                "Terminal too small ({}x{}). Minimum size is 40x10.",
                width, height
            )));
        }

        Ok(())
    }
}

impl Trainer for TerminalTrainer {
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        // Check terminal size before starting
        self.check_terminal_size()?;

        // Initialize if not already done
        self.initialize()?;

        // Run the session using the controller
        self.controller.run_session(session, &self.config)
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        self.controller.show_message(message, &self.config)
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        self.controller.show_error(error, &self.config)
    }

    fn clear(&mut self) -> Result<()> {
        self.controller.clear(&self.config)
    }
}

// Re-export commonly used types from sub-modules
pub use display::{CompletionResults, DisplayManager, ScreenLayout};
pub use input::{InputEvent, InputHandler, TypingProcessor};
pub use manager::TerminalManager;
pub use renderer::{CharState, TextRenderer, TextStyle};
pub use session::{BlockPracticeResult, SessionController};
pub use stats::{LiveStatistics, PerformanceGrade, StatisticsTracker};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn test_terminal_trainer_creation() {
        let config = Config::default();
        let trainer = TerminalTrainer::new(config.ui);

        // Just ensure it can be created without panicking
        // We can't test much more without a real terminal
        assert!(true);
    }

    #[test]
    fn test_terminal_size_validation() {
        let config = Config::default();
        let trainer = TerminalTrainer::new(config.ui);

        // This will fail in test environment since there's no terminal
        // but it tests the error handling path
        let result = trainer.check_terminal_size();
        assert!(result.is_err());
    }

    #[test]
    fn test_module_exports() {
        // Test that all expected types are available
        let _manager = TerminalManager::new();
        let _input_handler = InputHandler::new();
        let _stats_tracker = StatisticsTracker::new();
        let _controller = session::SessionController::new();

        // Test enums
        let _event = InputEvent::None;
        let _style = TextStyle::Normal;
        let _char_state = CharState::Upcoming;
        let _grade = PerformanceGrade::Good;
    }
}
