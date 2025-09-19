//! Terminal-based user interface implementation

use crate::config::UiConfig;
use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::Trainer;
use crate::Result;

/// Terminal-based trainer implementation
pub struct TerminalTrainer {
    #[allow(dead_code)]
    config: UiConfig,
}

impl TerminalTrainer {
    /// Create a new terminal trainer
    pub fn new(config: UiConfig) -> Self {
        Self { config }
    }
}

impl Trainer for TerminalTrainer {
    fn run_session(&mut self, _session: &mut TrainingSession) -> Result<SessionSummary> {
        // TODO: Implement full terminal-based training session
        // This is a placeholder implementation

        println!("🚧 Terminal UI is not yet fully implemented!");
        println!("This will be a rich terminal interface with:");
        println!("  - Real-time typing display");
        println!("  - Color-coded feedback (green=correct, red=errors)");
        println!("  - Live statistics (WPM, accuracy)");
        println!("  - Progress indicators");
        println!("  - Keyboard navigation");

        // For now, just return a basic summary
        Ok(SessionSummary {
            state: crate::dictionary::types::SessionState::Stopped,
            total_blocks_attempted: 0,
            elapsed_time: std::time::Duration::from_secs(0),
            overall_stats: None,
            block_results: vec![],
            average_result: crate::core::TrainingResult::Poor,
        })
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        println!("ℹ️  {}", message);
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        eprintln!("❌ {}", error);
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        // TODO: Implement terminal clearing
        println!("\n{}", "─".repeat(50));
        Ok(())
    }
}
