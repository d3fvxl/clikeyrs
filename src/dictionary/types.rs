//! Types for training sessions and session management

use crate::core::{SemanticBlock, Statistics, TrainingResult};
use crate::dictionary::iterator::{DictionaryIterator, IteratorConfig};
use std::time::{Duration, Instant};

/// Configuration for a training session
#[derive(Debug, Clone)]
pub struct SessionConfig {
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
    /// Random seed for block shuffling (None for truly random)
    pub shuffle_seed: Option<u64>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_duration: None,
            block_limit: None,
            min_block_size: Some(5),
            max_block_size: None,
            include_comments: true,
            include_imports: false,
            shuffle_blocks: true,
            repeat_blocks: false,
            target_accuracy: 95.0,
            target_wpm: 30.0,
            shuffle_seed: None,
        }
    }
}

impl SessionConfig {
    /// Create a beginner session configuration (smaller blocks, easier targets)
    pub fn beginner() -> Self {
        Self {
            max_block_size: Some(50),
            target_accuracy: 85.0,
            target_wpm: 20.0,
            ..Default::default()
        }
    }

    /// Create an intermediate session configuration
    pub fn intermediate() -> Self {
        Self {
            max_block_size: Some(100),
            target_accuracy: 90.0,
            target_wpm: 30.0,
            ..Default::default()
        }
    }

    /// Create an advanced session configuration (larger blocks, higher targets)
    pub fn advanced() -> Self {
        Self {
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

    /// Set shuffle seed for reproducible randomization
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.shuffle_seed = Some(seed);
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
            shuffle: self.shuffle_blocks,
            repeat: self.repeat_blocks,
            max_iterations: self.block_limit,
            filter,
            prioritize_unseen: true,
            shuffle_seed: self.shuffle_seed,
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
    use crate::core::token::SemanticBlockType;
    use crate::core::{Language, Token, TokenType};

    fn create_test_block(content: &str) -> SemanticBlock {
        let token = Token::new(
            content.to_string(),
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        SemanticBlock::new(vec![token], SemanticBlockType::Expression)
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

    #[test]
    fn test_session_config_presets() {
        let beginner = SessionConfig::beginner();
        assert_eq!(beginner.max_block_size, Some(50));
        assert_eq!(beginner.target_accuracy, 85.0);
        assert_eq!(beginner.target_wpm, 20.0);

        let intermediate = SessionConfig::intermediate();
        assert_eq!(intermediate.max_block_size, Some(100));
        assert_eq!(intermediate.target_accuracy, 90.0);

        let advanced = SessionConfig::advanced();
        assert_eq!(advanced.max_block_size, Some(200));
        assert_eq!(advanced.target_wpm, 40.0);
    }

    #[test]
    fn test_session_config_builders() {
        let config = SessionConfig::default()
            .with_duration(Duration::from_secs(300))
            .with_block_limit(10)
            .with_targets(97.5, 55.0)
            .with_seed(42);

        assert_eq!(config.max_duration, Some(Duration::from_secs(300)));
        assert_eq!(config.block_limit, Some(10));
        assert_eq!(config.target_accuracy, 97.5);
        assert_eq!(config.target_wpm, 55.0);
        assert_eq!(config.shuffle_seed, Some(42));
    }

    #[test]
    fn test_session_config_to_iterator_config() {
        let config = SessionConfig {
            min_block_size: Some(3),
            max_block_size: Some(80),
            include_comments: false,
            include_imports: true,
            shuffle_blocks: false,
            repeat_blocks: true,
            block_limit: Some(7),
            shuffle_seed: Some(99),
            ..Default::default()
        };

        let iter_config = config.to_iterator_config();
        assert!(!iter_config.shuffle);
        assert!(iter_config.repeat);
        assert_eq!(iter_config.max_iterations, Some(7));
        assert_eq!(iter_config.shuffle_seed, Some(99));
        assert!(iter_config.prioritize_unseen);
        assert_eq!(iter_config.filter.min_size, Some(3));
        assert_eq!(iter_config.filter.max_size, Some(80));
        assert!(!iter_config.filter.include_comments);
        assert!(iter_config.filter.include_imports);
    }

    #[test]
    fn test_invalid_state_transitions() {
        let blocks = vec![create_test_block("some_block_content")];
        let mut session = TrainingSession::new(blocks, SessionConfig::default().with_seed(1));

        // Pause and resume require an active session
        assert!(session.pause().is_err());
        assert!(session.resume().is_err());

        // next_block requires an active session
        assert_eq!(session.next_block(), Err(SessionError::SessionNotActive));

        session.start().unwrap();

        // Starting an already active session is invalid
        let err = session.start().unwrap_err();
        assert!(matches!(
            err,
            SessionError::InvalidStateTransition {
                from: SessionState::Active,
                to: SessionState::Active,
            }
        ));
    }

    #[test]
    fn test_start_from_paused_resumes() {
        let blocks = vec![create_test_block("some_block_content")];
        let mut session = TrainingSession::new(blocks, SessionConfig::default().with_seed(1));

        session.start().unwrap();
        session.pause().unwrap();
        assert_eq!(session.state(), SessionState::Paused);

        // start() on a paused session should resume it
        session.start().unwrap();
        assert_eq!(session.state(), SessionState::Active);
    }

    #[test]
    fn test_record_without_current_block() {
        let blocks = vec![create_test_block("some_block_content")];
        let mut session = TrainingSession::new(blocks, SessionConfig::default().with_seed(1));

        let stats = Statistics::new(10, 0, Duration::from_secs(60), 10);
        assert_eq!(
            session.record_block_result(stats),
            Err(SessionError::NoCurrentBlock)
        );
    }

    #[test]
    fn test_full_session_flow_with_fixed_seed() {
        let blocks = vec![
            create_test_block("let alpha = 1;"),
            create_test_block("let beta = 2;"),
            create_test_block("let gamma = 3;"),
        ];
        let config = SessionConfig::default()
            .with_seed(42)
            .with_targets(90.0, 0.0);
        let mut session = TrainingSession::new(blocks, config.clone());

        assert_eq!(session.elapsed_time(), Duration::from_secs(0));

        session.start().unwrap();
        assert!(session.current_block().is_some());
        assert!(session.should_continue());

        // Good: 96.7% accuracy at 30 WPM
        session
            .record_block_result(Statistics::new(150, 5, Duration::from_secs(60), 155))
            .unwrap();

        assert!(session.next_block().unwrap().is_some());
        // Excellent: 99% accuracy at 40 WPM
        session
            .record_block_result(Statistics::new(200, 2, Duration::from_secs(60), 210))
            .unwrap();

        assert!(session.next_block().unwrap().is_some());
        // Perfect: 100% accuracy at 50 WPM
        session
            .record_block_result(Statistics::new(250, 0, Duration::from_secs(60), 250))
            .unwrap();

        // All blocks consumed
        assert!(session.next_block().unwrap().is_none());

        let progress = session.progress();
        assert_eq!(progress.blocks_completed, 3);
        assert_eq!(progress.total_blocks, 3);
        assert_eq!(progress.block_progress_percentage, 100.0);

        let summary = session.complete();
        assert_eq!(session.state(), SessionState::Completed);
        assert_eq!(summary.state, SessionState::Completed);
        assert_eq!(summary.total_blocks_attempted, 3);
        assert_eq!(summary.average_result, TrainingResult::Excellent);
        assert_eq!(summary.success_rate(), 100.0);

        let overall = summary.overall_stats.as_ref().unwrap();
        assert_eq!(overall.total_characters, 600);
        assert_eq!(overall.errors, 7);
        assert_eq!(overall.raw_keystrokes, 615);

        // Aggregated accuracy is 98.8%, above the 90% target (target WPM is 0)
        assert!(summary.is_successful(&config));
    }

    #[test]
    fn test_stop_without_results_produces_empty_summary() {
        let blocks = vec![create_test_block("some_block_content")];
        let mut session = TrainingSession::new(blocks, SessionConfig::default().with_seed(1));

        let summary = session.stop();
        assert_eq!(summary.state, SessionState::Stopped);
        assert_eq!(summary.total_blocks_attempted, 0);
        assert!(summary.overall_stats.is_none());
        assert!(summary.block_results.is_empty());
        assert_eq!(summary.average_result, TrainingResult::Poor);

        // No stats means the session cannot be successful
        assert!(!summary.is_successful(&SessionConfig::default()));
        assert_eq!(summary.success_rate(), 0.0);
    }

    #[test]
    fn test_should_continue_respects_block_limit() {
        let blocks = vec![
            create_test_block("first_block_content"),
            create_test_block("second_block_content"),
        ];
        let config = SessionConfig::default().with_seed(3).with_block_limit(1);
        let mut session = TrainingSession::new(blocks, config);

        assert!(!session.should_continue()); // Not started yet

        session.start().unwrap();
        assert!(session.should_continue());

        session
            .record_block_result(Statistics::new(20, 0, Duration::from_secs(60), 20))
            .unwrap();
        assert!(!session.should_continue());

        // Progress caps total blocks at the configured limit
        let progress = session.progress();
        assert_eq!(progress.total_blocks, 1);
        assert_eq!(progress.blocks_completed, 1);
    }

    #[test]
    fn test_zero_duration_limit_stops_session() {
        let blocks = vec![create_test_block("some_block_content")];
        let config = SessionConfig::default()
            .with_seed(5)
            .with_duration(Duration::from_secs(0));
        let mut session = TrainingSession::new(blocks, config);

        session.start().unwrap();

        // Time limit is already reached, so no block is served
        assert!(session.next_block().unwrap().is_none());
        assert!(!session.should_continue());

        let progress = session.progress();
        assert_eq!(progress.time_progress_percentage, 100.0);
    }

    #[test]
    fn test_poor_results_drag_down_summary() {
        let blocks = vec![create_test_block("some_block_content")];
        let mut session = TrainingSession::new(blocks, SessionConfig::default().with_seed(7));

        session.start().unwrap();
        // Poor: 20% accuracy at 2 WPM
        session
            .record_block_result(Statistics::new(10, 8, Duration::from_secs(60), 20))
            .unwrap();

        let summary = session.stop();
        assert_eq!(summary.state, SessionState::Stopped);
        assert_eq!(summary.average_result, TrainingResult::Poor);
        assert_eq!(summary.success_rate(), 0.0);
    }

    #[test]
    fn test_session_config_accessor() {
        let blocks = vec![create_test_block("some_block_content")];
        let config = SessionConfig::default().with_seed(11).with_block_limit(4);
        let session = TrainingSession::new(blocks, config);

        assert_eq!(session.config().block_limit, Some(4));
        assert_eq!(session.config().shuffle_seed, Some(11));
    }

    #[test]
    fn test_session_error_display() {
        let transition = SessionError::InvalidStateTransition {
            from: SessionState::NotStarted,
            to: SessionState::Paused,
        };
        assert!(transition.to_string().contains("Invalid state transition"));

        assert_eq!(
            SessionError::SessionNotActive.to_string(),
            "Session is not currently active"
        );
        assert_eq!(
            SessionError::NoCurrentBlock.to_string(),
            "No current block available"
        );
        assert!(SessionError::InvalidConfiguration("bad".to_string())
            .to_string()
            .contains("bad"));
    }
}
