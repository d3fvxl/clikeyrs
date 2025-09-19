//! Statistics and training result tracking for typing sessions

use std::time::{Duration, Instant};

/// Training session statistics
#[derive(Debug, Clone, PartialEq)]
pub struct Statistics {
    /// Words per minute (calculated as characters / 5 / minutes)
    pub words_per_minute: f64,
    /// Accuracy percentage (0.0 to 100.0)
    pub accuracy_percentage: f64,
    /// Total characters typed (including corrections)
    pub total_characters: usize,
    /// Number of typing errors made
    pub errors: usize,
    /// Time taken for the session in seconds
    pub time_taken: Duration,
    /// Raw keystrokes (including backspaces and corrections)
    pub raw_keystrokes: usize,
    /// Net characters (total - errors)
    pub net_characters: usize,
    /// Characters per minute (raw typing speed)
    pub chars_per_minute: f64,
}

impl Statistics {
    /// Create new statistics from session data
    pub fn new(
        total_characters: usize,
        errors: usize,
        time_taken: Duration,
        raw_keystrokes: usize,
    ) -> Self {
        let minutes = time_taken.as_secs_f64() / 60.0;
        let net_characters = total_characters.saturating_sub(errors);

        let words_per_minute = if minutes > 0.0 {
            (total_characters as f64) / 5.0 / minutes
        } else {
            0.0
        };

        let chars_per_minute = if minutes > 0.0 {
            (total_characters as f64) / minutes
        } else {
            0.0
        };

        let accuracy_percentage = if total_characters > 0 {
            (net_characters as f64 / total_characters as f64) * 100.0
        } else {
            100.0
        };

        Self {
            words_per_minute,
            accuracy_percentage,
            total_characters,
            errors,
            time_taken,
            raw_keystrokes,
            net_characters,
            chars_per_minute,
        }
    }

    /// Calculate gross WPM (including errors)
    pub fn gross_wpm(&self) -> f64 {
        let minutes = self.time_taken.as_secs_f64() / 60.0;
        if minutes > 0.0 {
            (self.total_characters as f64) / 5.0 / minutes
        } else {
            0.0
        }
    }

    /// Calculate net WPM (excluding errors)
    pub fn net_wpm(&self) -> f64 {
        let minutes = self.time_taken.as_secs_f64() / 60.0;
        if minutes > 0.0 {
            (self.net_characters as f64) / 5.0 / minutes
        } else {
            0.0
        }
    }

    /// Get error rate (errors per minute)
    pub fn error_rate(&self) -> f64 {
        let minutes = self.time_taken.as_secs_f64() / 60.0;
        if minutes > 0.0 {
            self.errors as f64 / minutes
        } else {
            0.0
        }
    }

    /// Check if this represents a good typing session
    pub fn is_good_session(&self, target_wpm: f64, target_accuracy: f64) -> bool {
        self.words_per_minute >= target_wpm && self.accuracy_percentage >= target_accuracy
    }
}

/// Overall result classification for a training session
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingResult {
    /// Perfect session - no errors, high speed
    Perfect,
    /// Excellent session - very few errors, good speed
    Excellent,
    /// Good session - acceptable errors and speed
    Good,
    /// Fair session - needs improvement in speed or accuracy
    Fair,
    /// Poor session - significant issues with speed or accuracy
    Poor,
}

impl TrainingResult {
    /// Determine training result based on statistics
    pub fn from_statistics(stats: &Statistics) -> Self {
        match (stats.accuracy_percentage, stats.words_per_minute) {
            // Perfect: 100% accuracy with good speed
            (acc, wpm) if acc >= 100.0 && wpm >= 40.0 => TrainingResult::Perfect,

            // Excellent: very high accuracy with decent speed
            (acc, wpm) if acc >= 98.0 && wpm >= 35.0 => TrainingResult::Excellent,

            // Good: high accuracy or good speed
            (acc, wpm) if acc >= 95.0 && wpm >= 25.0 => TrainingResult::Good,
            (acc, wpm) if acc >= 90.0 && wpm >= 35.0 => TrainingResult::Good,

            // Fair: acceptable performance
            (acc, wpm) if acc >= 85.0 && wpm >= 20.0 => TrainingResult::Fair,

            // Poor: needs significant improvement
            _ => TrainingResult::Poor,
        }
    }

    /// Get color code for terminal display
    pub fn color_code(&self) -> &'static str {
        match self {
            TrainingResult::Perfect => "\x1b[95m",   // Bright magenta
            TrainingResult::Excellent => "\x1b[92m", // Bright green
            TrainingResult::Good => "\x1b[93m",      // Bright yellow
            TrainingResult::Fair => "\x1b[94m",      // Bright blue
            TrainingResult::Poor => "\x1b[91m",      // Bright red
        }
    }

    /// Get emoji representation
    pub fn emoji(&self) -> &'static str {
        match self {
            TrainingResult::Perfect => "🏆",
            TrainingResult::Excellent => "⭐",
            TrainingResult::Good => "👍",
            TrainingResult::Fair => "👌",
            TrainingResult::Poor => "📈",
        }
    }

    /// Get descriptive message
    pub fn message(&self) -> &'static str {
        match self {
            TrainingResult::Perfect => "Perfect! Flawless typing!",
            TrainingResult::Excellent => "Excellent work! Very impressive!",
            TrainingResult::Good => "Good job! Keep it up!",
            TrainingResult::Fair => "Fair performance. Room for improvement.",
            TrainingResult::Poor => "Keep practicing! You'll get better!",
        }
    }
}

/// Session tracker for real-time statistics during training
pub struct SessionTracker {
    start_time: Option<Instant>,
    total_chars: usize,
    correct_chars: usize,
    errors: usize,
    raw_keystrokes: usize,
}

impl SessionTracker {
    /// Create a new session tracker
    pub fn new() -> Self {
        Self {
            start_time: None,
            total_chars: 0,
            correct_chars: 0,
            errors: 0,
            raw_keystrokes: 0,
        }
    }

    /// Start tracking a new session
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.total_chars = 0;
        self.correct_chars = 0;
        self.errors = 0;
        self.raw_keystrokes = 0;
    }

    /// Record a correct character
    pub fn record_correct_char(&mut self) {
        self.total_chars += 1;
        self.correct_chars += 1;
        self.raw_keystrokes += 1;
    }

    /// Record an incorrect character (error)
    pub fn record_error(&mut self) {
        self.total_chars += 1;
        self.errors += 1;
        self.raw_keystrokes += 1;
    }

    /// Record a backspace/correction
    pub fn record_correction(&mut self) {
        self.raw_keystrokes += 1;
    }

    /// Get current statistics (during session)
    pub fn current_stats(&self) -> Option<Statistics> {
        let start_time = self.start_time?;
        let elapsed = start_time.elapsed();

        Some(Statistics::new(
            self.total_chars,
            self.errors,
            elapsed,
            self.raw_keystrokes,
        ))
    }

    /// Finish the session and get final statistics
    pub fn finish(self) -> Option<Statistics> {
        let start_time = self.start_time?;
        let elapsed = start_time.elapsed();

        Some(Statistics::new(
            self.total_chars,
            self.errors,
            elapsed,
            self.raw_keystrokes,
        ))
    }

    /// Check if session has started
    pub fn is_started(&self) -> bool {
        self.start_time.is_some()
    }

    /// Get current accuracy percentage
    pub fn current_accuracy(&self) -> f64 {
        if self.total_chars > 0 {
            (self.correct_chars as f64 / self.total_chars as f64) * 100.0
        } else {
            100.0
        }
    }

    /// Get current WPM
    pub fn current_wpm(&self) -> f64 {
        if let Some(start_time) = self.start_time {
            let minutes = start_time.elapsed().as_secs_f64() / 60.0;
            if minutes > 0.0 {
                (self.total_chars as f64) / 5.0 / minutes
            } else {
                0.0
            }
        } else {
            0.0
        }
    }
}

impl Default for SessionTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_statistics_calculation() {
        let stats = Statistics::new(100, 5, Duration::from_secs(60), 110);

        assert_eq!(stats.total_characters, 100);
        assert_eq!(stats.errors, 5);
        assert_eq!(stats.net_characters, 95);
        assert_eq!(stats.accuracy_percentage, 95.0);
        assert_eq!(stats.words_per_minute, 20.0); // 100 chars / 5 / 1 minute
    }

    #[test]
    fn test_training_result_classification() {
        let perfect_stats = Statistics::new(200, 0, Duration::from_secs(60), 200);
        assert_eq!(
            TrainingResult::from_statistics(&perfect_stats),
            TrainingResult::Perfect
        );

        let poor_stats = Statistics::new(50, 20, Duration::from_secs(60), 70);
        assert_eq!(
            TrainingResult::from_statistics(&poor_stats),
            TrainingResult::Poor
        );
    }

    #[test]
    fn test_session_tracker() {
        let mut tracker = SessionTracker::new();
        tracker.start();

        tracker.record_correct_char();
        tracker.record_correct_char();
        tracker.record_error();

        assert!((tracker.current_accuracy() - 66.66666666666667).abs() < 0.0001);
        assert!(tracker.is_started());
    }
}
