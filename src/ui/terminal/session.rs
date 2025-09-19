//! Session controller for training session orchestration
//!
//! Coordinates the training session flow, manages state transitions,
//! and orchestrates interactions between input, display, and statistics.

use crate::config::UiConfig;
use crate::core::Statistics;
use crate::dictionary::types::{SessionSummary, TrainingSession};
use std::io;
use std::time::{Duration, Instant};

use super::display::{CompletionResults, DisplayManager};
use super::input::{InputEvent, InputHandler, TypingProcessor};
use super::manager::TerminalManager;
use super::stats::StatisticsTracker;

/// Result of a single block practice session
#[derive(Debug, Clone)]
pub struct BlockPracticeResult {
    pub chars_typed: usize,
    pub errors: Vec<bool>,
    pub duration: Duration,
    pub completed: bool,
    pub interrupted: bool,
}

/// Session controller for managing training flow
pub struct SessionController {
    terminal: TerminalManager,
    input_handler: InputHandler,
    stats_tracker: StatisticsTracker,
}

impl SessionController {
    /// Create a new session controller
    pub fn new() -> Self {
        Self {
            terminal: TerminalManager::new(),
            input_handler: InputHandler::new(),
            stats_tracker: StatisticsTracker::new(),
        }
    }

    /// Initialize the session controller
    pub fn initialize(&mut self) -> io::Result<()> {
        self.terminal.setup()?;
        Ok(())
    }

    /// Run a complete training session
    pub fn run_session(
        &mut self,
        session: &mut TrainingSession,
        config: &UiConfig,
    ) -> crate::Result<SessionSummary> {
        // Start the session
        session
            .start()
            .map_err(|e| crate::Error::Training(format!("Failed to start session: {}", e)))?;

        let session_result = self.run_session_loop(session, config);

        // Always cleanup terminal
        let _ = self.terminal.cleanup();

        // Handle session result
        match session_result {
            Ok(summary) => Ok(summary),
            Err(e) => {
                // If session was interrupted, stop gracefully
                if e.to_string().contains("interrupted") {
                    Ok(session.stop())
                } else {
                    Err(e)
                }
            }
        }
    }

    /// Main session loop
    fn run_session_loop(
        &mut self,
        session: &mut TrainingSession,
        config: &UiConfig,
    ) -> crate::Result<SessionSummary> {
        while session.should_continue() {
            if let Ok(Some(block)) = session.next_block() {
                let block_text = block.text_content();

                // Practice this block
                match self.practice_single_block(&block_text, config) {
                    Ok(result) => {
                        // Handle interruption
                        if result.interrupted {
                            return Ok(session.stop());
                        }

                        // Skip if no progress was made
                        if result.chars_typed == 0 {
                            continue;
                        }

                        // Record results
                        let stats = self.create_statistics(&result);
                        session
                            .record_block_result(stats)
                            .map_err(|e| crate::Error::Training(format!("Failed to record result: {}", e)))?;

                        // Show completion
                        let completion = self.create_completion_results(&result);
                        match self.show_completion_screen(&completion, config) {
                            Ok(_) => {
                                // Wait for user to continue
                                match self.input_handler.wait_for_any_key() {
                                    Ok(InputEvent::Exit) | Ok(InputEvent::Cancel) => {
                                        return Ok(session.stop());
                                    }
                                    Err(_) => {
                                        return Ok(session.stop());
                                    }
                                    _ => {} // Continue to next block
                                }
                            }
                            Err(_) => {
                                // If display fails, user likely interrupted
                                return Ok(session.stop());
                            }
                        }
                    }
                    Err(e) => {
                        if e.to_string().contains("interrupted") {
                            return Ok(session.stop());
                        }
                        return Err(crate::Error::Training(format!("Practice error: {}", e)));
                    }
                }
            } else {
                break; // No more blocks
            }
        }

        Ok(session.complete())
    }

    /// Practice a single block (handles its own display)
    fn practice_single_block(
        &mut self,
        block_text: &str,
        config: &UiConfig,
    ) -> io::Result<BlockPracticeResult> {
        let start_time = Instant::now();
        let mut typing_processor = TypingProcessor::new(block_text);
        let mut errors = Vec::new();
        self.stats_tracker.reset();
        self.stats_tracker.start();

        loop {
            // Create display for this iteration
            let mut display = DisplayManager::new(&self.terminal, config)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("Failed to create display: {}", e)))?;

            // Update display layout if needed
            display.update_layout()?;

            // Clear and display content
            display.clear()?;
            display.display_title("🎯 Keyboard Trainer")?;
            display.display_code_block(block_text, typing_processor.position(), &errors)?;

            // Display statistics
            self.display_current_stats(&display, &start_time, typing_processor.position(), &errors)?;

            // Display progress
            let progress = typing_processor.completion_percentage() / 100.0;
            display.display_progress(progress)?;

            display.flush()?;

            // Check if completed
            if typing_processor.is_complete() {
                break;
            }

            // Handle input
            match self.input_handler.poll_input()? {
                InputEvent::Character(ch) => {
                    if let Some(typing_result) = typing_processor.process_char(ch) {
                        errors.push(!typing_result.is_correct);

                        if typing_result.is_correct {
                            self.stats_tracker.record_correct_char();
                        } else {
                            self.stats_tracker.record_error();
                        }
                    }
                }
                InputEvent::Exit | InputEvent::Cancel => {
                    return Ok(BlockPracticeResult {
                        chars_typed: typing_processor.position(),
                        errors,
                        duration: start_time.elapsed(),
                        completed: false,
                        interrupted: true,
                    });
                }
                InputEvent::Backspace => {
                    // For now, ignore backspace (can be enhanced later)
                    self.stats_tracker.record_correction();
                }
                InputEvent::None => {
                    // No input, continue
                    continue;
                }
            }

            // Small delay for smoother experience
            std::thread::sleep(Duration::from_millis(10));
        }

        Ok(BlockPracticeResult {
            chars_typed: typing_processor.position(),
            errors,
            duration: start_time.elapsed(),
            completed: true,
            interrupted: false,
        })
    }

    /// Display current statistics
    fn display_current_stats(
        &self,
        display: &DisplayManager,
        start_time: &Instant,
        chars_typed: usize,
        errors: &[bool],
    ) -> io::Result<()> {
        let elapsed = start_time.elapsed();
        let minutes = elapsed.as_secs() / 60;
        let seconds = elapsed.as_secs() % 60;

        let error_count = errors.iter().filter(|&&e| e).count();
        let accuracy = if chars_typed > 0 {
            ((chars_typed - error_count) as f64 / chars_typed as f64 * 100.0) as u32
        } else {
            100
        };

        let wpm = if elapsed.as_secs() > 0 {
            (chars_typed as f64 / 5.0) / (elapsed.as_secs() as f64 / 60.0)
        } else {
            0.0
        };

        display.display_stats(
            minutes as u32,
            seconds as u32,
            chars_typed,
            error_count,
            accuracy,
            wpm,
        )
    }

    /// Create statistics from practice result
    fn create_statistics(&self, result: &BlockPracticeResult) -> Statistics {
        let error_count = result.errors.iter().filter(|&&e| e).count();
        Statistics::new(result.chars_typed, error_count, result.duration, result.chars_typed)
    }

    /// Create completion results for display
    fn create_completion_results(&self, result: &BlockPracticeResult) -> CompletionResults {
        let error_count = result.errors.iter().filter(|&&e| e).count();
        let accuracy = if result.chars_typed > 0 {
            (result.chars_typed - error_count) as f64 / result.chars_typed as f64 * 100.0
        } else {
            100.0
        };

        let wpm = if result.duration.as_secs() > 0 {
            (result.chars_typed as f64 / 5.0) / (result.duration.as_secs() as f64 / 60.0)
        } else {
            0.0
        };

        CompletionResults::new(
            result.chars_typed,
            error_count,
            accuracy,
            wpm,
            result.duration.as_secs_f64(),
        )
    }

    /// Show completion screen
    fn show_completion_screen(
        &self,
        completion: &CompletionResults,
        config: &UiConfig,
    ) -> io::Result<()> {
        let display = DisplayManager::new(&self.terminal, config)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("Failed to create display: {}", e)))?;

        display.display_completion_summary(completion)
    }

    /// Get terminal size for external use
    pub fn terminal_size(&self) -> io::Result<(u16, u16)> {
        self.terminal.size()
    }

    /// Show a simple message
    pub fn show_message(&mut self, message: &str, config: &UiConfig) -> crate::Result<()> {
        if !self.terminal.is_setup() {
            self.terminal
                .setup()
                .map_err(|e| crate::Error::Training(format!("Failed to setup terminal: {}", e)))?;
        }

        let display = DisplayManager::new(&self.terminal, config)
            .map_err(|e| crate::Error::Training(format!("Failed to create display: {}", e)))?;

        display.clear().map_err(|e| crate::Error::Training(format!("Failed to clear screen: {}", e)))?;
        display.display_title(message).map_err(|e| crate::Error::Training(format!("Failed to display message: {}", e)))?;
        display.flush().map_err(|e| crate::Error::Training(format!("Failed to flush output: {}", e)))?;

        Ok(())
    }

    /// Show an error message
    pub fn show_error(&mut self, error: &str, config: &UiConfig) -> crate::Result<()> {
        if !self.terminal.is_setup() {
            self.terminal
                .setup()
                .map_err(|e| crate::Error::Training(format!("Failed to setup terminal: {}", e)))?;
        }

        let display = DisplayManager::new(&self.terminal, config)
            .map_err(|e| crate::Error::Training(format!("Failed to create display: {}", e)))?;

        display.clear().map_err(|e| crate::Error::Training(format!("Failed to clear screen: {}", e)))?;

        let error_message = format!("❌ Error: {}", error);
        display.display_title(&error_message).map_err(|e| crate::Error::Training(format!("Failed to display error: {}", e)))?;
        display.flush().map_err(|e| crate::Error::Training(format!("Failed to flush output: {}", e)))?;

        Ok(())
    }

    /// Clear the screen
    pub fn clear(&mut self, config: &UiConfig) -> crate::Result<()> {
        if !self.terminal.is_setup() {
            self.terminal
                .setup()
                .map_err(|e| crate::Error::Training(format!("Failed to setup terminal: {}", e)))?;
        }

        let display = DisplayManager::new(&self.terminal, config)
            .map_err(|e| crate::Error::Training(format!("Failed to create display: {}", e)))?;

        display.clear().map_err(|e| crate::Error::Training(format!("Failed to clear screen: {}", e)))?;
        Ok(())
    }
}

impl Default for SessionController {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SessionController {
    fn drop(&mut self) {
        // Ensure terminal cleanup
        let _ = self.terminal.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_practice_result() {
        let result = BlockPracticeResult {
            chars_typed: 100,
            errors: vec![false, true, false],
            duration: Duration::from_secs(60),
            completed: true,
            interrupted: false,
        };

        assert_eq!(result.chars_typed, 100);
        assert!(result.completed);
        assert!(!result.interrupted);
    }

    #[test]
    fn test_session_controller_creation() {
        let controller = SessionController::new();
        // Just ensure it can be created without panicking
        assert!(!controller.terminal.is_setup());
    }
}
