//! Types for training sessions and session management

use crate::core::{Difficulty, SemanticBlock, Statistics, TrainingResult};
use crate::dictionary::iterator::{DictionaryIterator, IteratorConfig};
use std::time::{Duration, Instant};

/// Configuration for a training session
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Target difficulty level for the session
    pub target_difficulty: Difficulty,
    /// Maximum duration for the session (None for unlimited)
    pub max_duration: Option<Duration>,
    /// Maximum number of blocks to practice (None for unlimited)
    pub block_limit: Option<usize>,
    /// Minimum block size to include
    pub min_block_size: Option<usize>,
    /// Maximum block size to include
    pub max_block_size: Option<usize>,
    /// Whether to include comment blocks
    pub include_comments: bool,
    /// Whether to include import blocks
    pub include_imports: bool,
    /// Whether to shuffle blocks randomly
    pub shuffle_blocks: bool,
    /// Whether to repeat blocks when exhausted
    pub repeat_blocks: bool,
    /// Target accuracy percentage for success
    pub target_accuracy: f64,
    /// Target words per minute for success
    pub target_wpm: f64,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            target_difficulty: Difficulty::Intermediate,
            max_duration: None,
            block_limit: None,
            min_block_size: Some(10),
            max_block_size: Some(100),
            include_comments: true,
            include_imports: false,
            shuffle_blocks: true,
            repeat_blocks: false,
            target_accuracy: 90.0,
            target_wpm: 30.0,
        }
    }
}

impl SessionConfig {
    /// Create a beginner session configuration
    pub fn beginner() -> Self {
        Self {
            target_difficulty: Difficulty::Beginner,
            max_block_size: Some(50),
            target_accuracy: 85.0,
            target_wpm: 20.0,
            ..Default::default()
        }
    }

    /// Create an intermediate session configuration
    pub fn intermediate() -> Self {
        Self {
            target_difficulty: Difficulty::Intermediate,
            max_block_size: Some(100),
            target_accuracy: 90.0,
            target_wpm: 30.0,
            ..Default::default()
        }
    }

    /// Create an advanced session configuration
    pub fn advanced() -> Self {
        Self {
            target_difficulty: Difficulty::Advanced,
            max_block_size: Some(200),
            target_accuracy: 95.0,
            target_wpm: 40.0,
            ..Default::default()
        }
    }

    /// Set maximum duration
    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.max_duration = Some(duration);
        self
    }

    /// Set block limit
    pub fn with_block_limit(mut self, limit: usize) -> Self {
        self.block_limit = Some(limit);
        self
    }

    /// Set target metrics
    pub fn with_targets(mut self, accuracy: f64, wpm: f64) -> Self {
        self.target_accuracy = accuracy;
        self.target_wpm = wpm;
        self
    }

    /// Convert to iterator configuration
    pub fn to_iterator_config(&self) -> IteratorConfig {
        use crate::dictionary::iterator::BlockFilter;

        let filter = BlockFilter {
            min_size: self.min_block_size,
            max_size: self.max_block_size,
            include_comments: self.include_comments,
            include_imports: self.include_imports,
            ..Default::default()
        };

        IteratorConfig {
            target_difficulty: self.target_difficulty,
            shuffle: self.shuffle_blocks,
            repeat: self.repeat_blocks,
            max_iterations: self.block_limit,
            filter,
            ..Default::default()
        }
    }
}

/// Current state of a training session
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    /// Session has not started yet
    NotStarted,
    /// Session is currently active
    Active,
    /// Session was paused by user
    Paused,
    /// Session completed successfully
    Completed,
    /// Session was stopped early by user
    Stopped,
    /// Session failed due to error
    Failed,
}

/// A training session manages the flow of typing practice
pub struct TrainingSession {
    /// Available blocks for this session
    blocks: Vec<SemanticBlock>,
    /// Session configuration
    config: SessionConfig,
    /// Iterator for traversing blocks
    iterator: DictionaryIterator,
    /// Current session state
    state: SessionState,
    /// Start time of the session
    start_time: Option<Instant>,
    /// Pause time tracking
    pause_time: Option<Instant>,
    /// Total paused duration
    total_pause_duration: Duration,
    /// Current block being practiced
    current_block: Option<SemanticBlock>,
    /// Session results
    results: Vec<BlockResult>,
    /// Overall session statistics
    overall_stats: Option<Statistics>,
}

impl TrainingSession {
    /// Create a new training session
    pub fn new(blocks: Vec<SemanticBlock>, config: SessionConfig) -> Self {
        let iterator_config = config.to_iterator_config();
        let iterator = DictionaryIterator::new(blocks.clone(), iterator_config);

        Self {
            blocks,
            config,
            iterator,
            state: SessionState::NotStarted,
            start_time: None,
            pause_time: None,
            total_pause_duration: Duration::from_secs(0),
            current_block: None,
            results: Vec::new(),
            overall_stats: None,
        }
    }

    /// Start the training session
    pub fn start(&mut self) -> Result<(), SessionError> {
        match self.state {
            SessionState::NotStarted => {
                self.state = SessionState::Active;
                self.start_time = Some(Instant::now());
                self.next_block()?;
                Ok(())
            }
            SessionState::Paused => self.resume(),
            _ => Err(SessionError::InvalidStateTransition {
                from: self.state,
                to: SessionState::Active,
            }),
        }
    }

    /// Pause the session
    pub fn pause(&mut self) -> Result<(), SessionError> {
        match self.state {
            SessionState::Active => {
                self.state = SessionState::Paused;
                self.pause_time = Some(Instant::now());
                Ok(())
            }
            _ => Err(SessionError::InvalidStateTransition {
                from: self.state,
                to: SessionState::Paused,
            }),
        }
    }

    /// Resume a paused session
    pub fn resume(&mut self) -> Result<(), SessionError> {
        match self.state {
            SessionState::Paused => {
                if let Some(pause_start) = self.pause_time {
                    self.total_pause_duration += pause_start.elapsed();
                    self.pause_time = None;
                }
                self.state = SessionState::Active;
                Ok(())
            }
            _ => Err(SessionError::InvalidStateTransition {
                from: self.state,
                to: SessionState::Active,
            }),
        }
    }

    /// Stop the session
    pub fn stop(&mut self) -> SessionSummary {
        self.state = SessionState::Stopped;
        self.finalize_session()
    }

    /// Complete the session successfully
    pub fn complete(&mut self) -> SessionSummary {
        self.state = SessionState::Completed;
        self.finalize_session()
    }

    /// Get the next block for practice
    pub fn next_block(&mut self) -> Result<Option<&SemanticBlock>, SessionError> {
        if !matches!(self.state, SessionState::Active) {
            return Err(SessionError::SessionNotActive);
        }

        // Check time limit
        if let Some(max_duration) = self.config.max_duration {
            if let Some(start_time) = self.start_time {
                let elapsed = start_time.elapsed() - self.total_pause_duration;
                if elapsed >= max_duration {
                    return Ok(None); // Time limit reached
                }
            }
        }

        self.current_block = self.iterator.next();
        Ok(self.current_block.as_ref())
    }

    /// Get the current block being practiced
    pub fn current_block(&self) -> Option<&SemanticBlock> {
        self.current_block.as_ref()
    }

    /// Record the result of practicing a block
    pub fn record_block_result(&mut self, stats: Statistics) -> Result<(), SessionError> {
        if let Some(block) = &self.current_block {
            let result = TrainingResult::from_statistics(&stats);
            let block_result = BlockResult {
                block: block.clone(),
                statistics: stats,
                result,
                timestamp: Instant::now(),
            };

            self.results.push(block_result);
            Ok(())
        } else {
            Err(SessionError::NoCurrentBlock)
        }
    }

    /// Get current session state
    pub fn state(&self) -> SessionState {
        self.state
    }

    /// Get session configuration
    pub fn config(&self) -> &SessionConfig {
        &self.config
    }

    /// Get elapsed time (excluding pauses)
    pub fn elapsed_time(&self) -> Duration {
        if let Some(start_time) = self.start_time {
            let total_elapsed = start_time.elapsed();
            let pause_duration = if let Some(pause_start) = self.pause_time {
                self.total_pause_duration + pause_start.elapsed()
            } else {
                self.total_pause_duration
            };
            total_elapsed - pause_duration
        } else {
            Duration::from_secs(0)
        }
    }

    /// Get current session progress
    pub fn progress(&self) -> SessionProgress {
        let blocks_completed = self.results.len();
        let total_blocks = if let Some(limit) = self.config.block_limit {
            limit.min(self.blocks.len())
        } else {
            self.blocks.len()
        };

        let time_progress = if let Some(max_duration) = self.config.max_duration {
            let elapsed = self.elapsed_time().as_secs_f64();
            let max_seconds = max_duration.as_secs_f64();
            (elapsed / max_seconds * 100.0).min(100.0)
        } else {
            0.0
        };

        let block_progress = if total_blocks > 0 {
            (blocks_completed as f64 / total_blocks as f64) * 100.0
        } else {
            100.0
        };

        SessionProgress {
            blocks_completed,
            total_blocks,
            block_progress_percentage: block_progress,
            time_progress_percentage: time_progress,
            elapsed_time: self.elapsed_time(),
        }
    }

    /// Check if session should continue
    pub fn should_continue(&self) -> bool {
        match self.state {
            SessionState::Active => {
                // Check time limit
                if let Some(max_duration) = self.config.max_duration {
                    if self.elapsed_time() >= max_duration {
                        return false;
                    }
                }

                // Check block limit
                if let Some(block_limit) = self.config.block_limit {
                    if self.results.len() >= block_limit {
                        return false;
                    }
                }

                true
            }
            _ => false,
        }
    }

    /// Finalize session and calculate overall statistics
    fn finalize_session(&mut self) -> SessionSummary {
        if self.results.is_empty() {
            return SessionSummary {
                state: self.state,
                total_blocks_attempted: 0,
                elapsed_time: self.elapsed_time(),
                overall_stats: None,
                block_results: vec![],
                average_result: TrainingResult::Poor,
            };
        }

        // Calculate overall statistics
        let total_chars: usize = self
            .results
            .iter()
            .map(|r| r.statistics.total_characters)
            .sum();

        let total_errors: usize = self.results.iter().map(|r| r.statistics.errors).sum();

        let total_keystrokes: usize = self
            .results
            .iter()
            .map(|r| r.statistics.raw_keystrokes)
            .sum();

        let overall_stats = Statistics::new(
            total_chars,
            total_errors,
            self.elapsed_time(),
            total_keystrokes,
        );

        // Calculate average result
        let result_scores: Vec<u32> = self
            .results
            .iter()
            .map(|r| match r.result {
                TrainingResult::Perfect => 5,
                TrainingResult::Excellent => 4,
                TrainingResult::Good => 3,
                TrainingResult::Fair => 2,
                TrainingResult::Poor => 1,
            })
            .collect();

        let average_score = result_scores.iter().sum::<u32>() as f64 / result_scores.len() as f64;
        let average_result = match average_score.round() as u32 {
            5 => TrainingResult::Perfect,
            4 => TrainingResult::Excellent,
            3 => TrainingResult::Good,
            2 => TrainingResult::Fair,
            _ => TrainingResult::Poor,
        };

        self.overall_stats = Some(overall_stats.clone());

        SessionSummary {
            state: self.state,
            total_blocks_attempted: self.results.len(),
            elapsed_time: self.elapsed_time(),
            overall_stats: Some(overall_stats),
            block_results: self.results.clone(),
            average_result,
        }
    }
}

/// Result of practicing a single block
#[derive(Debug, Clone)]
pub struct BlockResult {
    /// The block that was practiced
    pub block: SemanticBlock,
    /// Typing statistics for this block
    pub statistics: Statistics,
    /// Overall result classification
    pub result: TrainingResult,
    /// When this block was completed
    pub timestamp: Instant,
}

/// Progress information for a training session
#[derive(Debug, Clone)]
pub struct SessionProgress {
    /// Number of blocks completed
    pub blocks_completed: usize,
    /// Total number of blocks in session
    pub total_blocks: usize,
    /// Progress percentage based on blocks (0.0 to 100.0)
    pub block_progress_percentage: f64,
    /// Progress percentage based on time (0.0 to 100.0)
    pub time_progress_percentage: f64,
    /// Total elapsed time
    pub elapsed_time: Duration,
}

/// Summary of a completed training session
#[derive(Debug, Clone)]
pub struct SessionSummary {
    /// Final state of the session
    pub state: SessionState,
    /// Number of blocks attempted
    pub total_blocks_attempted: usize,
    /// Total elapsed time
    pub elapsed_time: Duration,
    /// Overall session statistics
    pub overall_stats: Option<Statistics>,
    /// Results for individual blocks
    pub block_results: Vec<BlockResult>,
    /// Average result across all blocks
    pub average_result: TrainingResult,
}

impl SessionSummary {
    /// Check if the session was successful based on targets
    pub fn is_successful(&self, config: &SessionConfig) -> bool {
        if let Some(stats) = &self.overall_stats {
            stats.accuracy_percentage >= config.target_accuracy
                && stats.words_per_minute >= config.target_wpm
        } else {
            false
        }
    }

    /// Get success rate (percentage of blocks with good or better results)
    pub fn success_rate(&self) -> f64 {
        if self.block_results.is_empty() {
            return 0.0;
        }

        let successful_blocks = self
            .block_results
            .iter()
            .filter(|r| {
                matches!(
                    r.result,
                    TrainingResult::Perfect | TrainingResult::Excellent | TrainingResult::Good
                )
            })
            .count();

        (successful_blocks as f64 / self.block_results.len() as f64) * 100.0
    }
}

/// Errors that can occur during session management
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// Invalid state transition attempted
    InvalidStateTransition {
        from: SessionState,
        to: SessionState,
    },
    /// Tried to perform operation when session not active
    SessionNotActive,
    /// No current block available
    NoCurrentBlock,
    /// Session configuration is invalid
    InvalidConfiguration(String),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::InvalidStateTransition { from, to } => {
                write!(f, "Invalid state transition from {:?} to {:?}", from, to)
            }
            SessionError::SessionNotActive => {
                write!(f, "Session is not currently active")
            }
            SessionError::NoCurrentBlock => {
                write!(f, "No current block available")
            }
            SessionError::InvalidConfiguration(msg) => {
                write!(f, "Invalid session configuration: {}", msg)
            }
        }
    }
}

impl std::error::Error for SessionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::token::{BlockDifficulty, SemanticBlockType};
    use crate::core::{Language, Token, TokenType};

    fn create_test_block(content: &str) -> SemanticBlock {
        let token = Token::new(
            content.to_string(),
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        SemanticBlock::new(
            vec![token],
            SemanticBlockType::Expression,
            BlockDifficulty::Easy,
        )
    }

    #[test]
    fn test_session_creation() {
        let blocks = vec![create_test_block("test")];
        let config = SessionConfig::default();
        let session = TrainingSession::new(blocks, config);

        assert_eq!(session.state(), SessionState::NotStarted);
    }

    #[test]
    fn test_session_state_transitions() {
        let blocks = vec![create_test_block("test")];
        let config = SessionConfig::default();
        let mut session = TrainingSession::new(blocks, config);

        // Start session
        assert!(session.start().is_ok());
        assert_eq!(session.state(), SessionState::Active);

        // Pause session
        assert!(session.pause().is_ok());
        assert_eq!(session.state(), SessionState::Paused);

        // Resume session
        assert!(session.resume().is_ok());
        assert_eq!(session.state(), SessionState::Active);
    }

    #[test]
    fn test_session_progress() {
        let blocks = vec![create_test_block("test1"), create_test_block("test2")];
        let config = SessionConfig::default();
        let session = TrainingSession::new(blocks, config);

        let progress = session.progress();
        assert_eq!(progress.blocks_completed, 0);
        assert_eq!(progress.total_blocks, 2);
        assert_eq!(progress.block_progress_percentage, 0.0);
    }
}
