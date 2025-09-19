//! Statistics tracker for real-time statistics calculation
//!
//! Handles real-time tracking of typing statistics during practice sessions,
//! providing live updates and calculations for display purposes.

use std::time::{Duration, Instant};

/// Real-time statistics tracker for typing sessions
pub struct StatisticsTracker {
    /// Session start time
    start_time: Option<Instant>,
    /// Total characters typed (including errors)
    total_chars: usize,
    /// Number of correct characters
    correct_chars: usize,
    /// Number of errors made
    errors: usize,
    /// Total keystrokes (including corrections)
    raw_keystrokes: usize,
    /// Last calculation time (for caching)
    last_calc_time: Option<Instant>,
    /// Cached statistics
    cached_stats: Option<LiveStatistics>,
}

impl StatisticsTracker {
    /// Create a new statistics tracker
    pub fn new() -> Self {
        Self {
            start_time: None,
            total_chars: 0,
            correct_chars: 0,
            errors: 0,
            raw_keystrokes: 0,
            last_calc_time: None,
            cached_stats: None,
        }
    }

    /// Start tracking a new session
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.reset_counters();
    }

    /// Reset all counters to zero
    pub fn reset(&mut self) {
        self.start_time = None;
        self.reset_counters();
    }

    /// Reset only the counters, keep start time
    fn reset_counters(&mut self) {
        self.total_chars = 0;
        self.correct_chars = 0;
        self.errors = 0;
        self.raw_keystrokes = 0;
        self.last_calc_time = None;
        self.cached_stats = None;
    }

    /// Record a correct character
    pub fn record_correct_char(&mut self) {
        self.total_chars += 1;
        self.correct_chars += 1;
        self.raw_keystrokes += 1;
        self.invalidate_cache();
    }

    /// Record an incorrect character (error)
    pub fn record_error(&mut self) {
        self.total_chars += 1;
        self.errors += 1;
        self.raw_keystrokes += 1;
        self.invalidate_cache();
    }

    /// Record a backspace/correction
    pub fn record_correction(&mut self) {
        self.raw_keystrokes += 1;
        self.invalidate_cache();
    }

    /// Get current live statistics
    pub fn current_stats(&mut self) -> Option<LiveStatistics> {
        let start_time = self.start_time?;
        let now = Instant::now();

        // Use cached stats if recent (within 100ms)
        if let Some(cached_time) = self.last_calc_time {
            if now.duration_since(cached_time) < Duration::from_millis(100) {
                return self.cached_stats.clone();
            }
        }

        let elapsed = now.duration_since(start_time);
        let stats = self.calculate_stats(elapsed);

        // Cache the results
        self.last_calc_time = Some(now);
        self.cached_stats = Some(stats.clone());

        Some(stats)
    }

    /// Calculate statistics for given elapsed time
    fn calculate_stats(&self, elapsed: Duration) -> LiveStatistics {
        let minutes = elapsed.as_secs_f64() / 60.0;

        let wpm = if minutes > 0.0 && self.total_chars > 0 {
            (self.total_chars as f64) / 5.0 / minutes
        } else {
            0.0
        };

        let net_wpm = if minutes > 0.0 && self.correct_chars > 0 {
            (self.correct_chars as f64) / 5.0 / minutes
        } else {
            0.0
        };

        let accuracy = if self.total_chars > 0 {
            (self.correct_chars as f64 / self.total_chars as f64) * 100.0
        } else {
            100.0
        };

        let chars_per_minute = if minutes > 0.0 {
            self.total_chars as f64 / minutes
        } else {
            0.0
        };

        let error_rate = if minutes > 0.0 {
            self.errors as f64 / minutes
        } else {
            0.0
        };

        LiveStatistics {
            elapsed,
            wpm,
            net_wpm,
            accuracy,
            total_chars: self.total_chars,
            correct_chars: self.correct_chars,
            errors: self.errors,
            raw_keystrokes: self.raw_keystrokes,
            chars_per_minute,
            error_rate,
        }
    }

    /// Invalidate cached statistics
    fn invalidate_cache(&mut self) {
        self.last_calc_time = None;
        self.cached_stats = None;
    }

    /// Get session duration
    pub fn elapsed_time(&self) -> Option<Duration> {
        self.start_time.map(|start| start.elapsed())
    }

    /// Check if session is active
    pub fn is_active(&self) -> bool {
        self.start_time.is_some()
    }

    /// Get basic counters (for quick access without calculations)
    pub fn counters(&self) -> SessionCounters {
        SessionCounters {
            total_chars: self.total_chars,
            correct_chars: self.correct_chars,
            errors: self.errors,
            raw_keystrokes: self.raw_keystrokes,
        }
    }
}

impl Default for StatisticsTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Live statistics calculated in real-time
#[derive(Debug, Clone)]
pub struct LiveStatistics {
    /// Elapsed time since session start
    pub elapsed: Duration,
    /// Gross words per minute (including errors)
    pub wpm: f64,
    /// Net words per minute (excluding errors)
    pub net_wpm: f64,
    /// Accuracy percentage (0.0 to 100.0)
    pub accuracy: f64,
    /// Total characters typed
    pub total_chars: usize,
    /// Correct characters typed
    pub correct_chars: usize,
    /// Number of errors
    pub errors: usize,
    /// Raw keystrokes (including corrections)
    pub raw_keystrokes: usize,
    /// Characters per minute
    pub chars_per_minute: f64,
    /// Errors per minute
    pub error_rate: f64,
}

impl LiveStatistics {
    /// Format elapsed time as MM:SS
    pub fn format_time(&self) -> String {
        let total_seconds = self.elapsed.as_secs();
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        format!("{:02}:{:02}", minutes, seconds)
    }

    /// Get accuracy as integer percentage
    pub fn accuracy_percent(&self) -> u32 {
        self.accuracy.round() as u32
    }

    /// Get WPM as integer
    pub fn wpm_int(&self) -> u32 {
        self.wpm.round() as u32
    }

    /// Check if statistics indicate good performance
    pub fn is_good_performance(&self, target_wpm: f64, target_accuracy: f64) -> bool {
        self.net_wpm >= target_wpm && self.accuracy >= target_accuracy
    }

    /// Get performance grade
    pub fn performance_grade(&self) -> PerformanceGrade {
        match (self.accuracy, self.net_wpm) {
            (acc, wpm) if acc >= 98.0 && wpm >= 50.0 => PerformanceGrade::Excellent,
            (acc, wpm) if acc >= 95.0 && wpm >= 40.0 => PerformanceGrade::Good,
            (acc, wpm) if acc >= 90.0 && wpm >= 30.0 => PerformanceGrade::Average,
            (acc, wpm) if acc >= 80.0 && wpm >= 20.0 => PerformanceGrade::Fair,
            _ => PerformanceGrade::Poor,
        }
    }
}

/// Basic session counters (without calculations)
#[derive(Debug, Clone)]
pub struct SessionCounters {
    pub total_chars: usize,
    pub correct_chars: usize,
    pub errors: usize,
    pub raw_keystrokes: usize,
}

/// Performance grade classification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceGrade {
    Excellent,
    Good,
    Average,
    Fair,
    Poor,
}

impl PerformanceGrade {
    /// Get emoji representation
    pub fn emoji(&self) -> &'static str {
        match self {
            PerformanceGrade::Excellent => "⭐",
            PerformanceGrade::Good => "👍",
            PerformanceGrade::Average => "👌",
            PerformanceGrade::Fair => "📈",
            PerformanceGrade::Poor => "💪",
        }
    }

    /// Get descriptive message
    pub fn message(&self) -> &'static str {
        match self {
            PerformanceGrade::Excellent => "Excellent typing!",
            PerformanceGrade::Good => "Good performance!",
            PerformanceGrade::Average => "Average performance",
            PerformanceGrade::Fair => "Keep practicing!",
            PerformanceGrade::Poor => "Practice makes perfect!",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_statistics_tracker_creation() {
        let tracker = StatisticsTracker::new();
        assert!(!tracker.is_active());
        assert!(tracker.current_stats().is_none());
    }

    #[test]
    fn test_recording_chars() {
        let mut tracker = StatisticsTracker::new();
        tracker.start();

        tracker.record_correct_char();
        tracker.record_error();
        tracker.record_correction();

        let counters = tracker.counters();
        assert_eq!(counters.total_chars, 2);
        assert_eq!(counters.correct_chars, 1);
        assert_eq!(counters.errors, 1);
        assert_eq!(counters.raw_keystrokes, 3);
    }

    #[test]
    fn test_live_statistics() {
        let mut tracker = StatisticsTracker::new();
        tracker.start();

        // Record some typing
        for _ in 0..10 {
            tracker.record_correct_char();
        }
        tracker.record_error();

        let stats = tracker.current_stats().unwrap();
        assert_eq!(stats.total_chars, 11);
        assert_eq!(stats.correct_chars, 10);
        assert_eq!(stats.errors, 1);
        assert!((stats.accuracy - 90.909).abs() < 0.1); // 10/11 * 100
    }

    #[test]
    fn test_performance_grade() {
        let stats = LiveStatistics {
            elapsed: Duration::from_secs(60),
            wpm: 50.0,
            net_wpm: 50.0,
            accuracy: 98.0,
            total_chars: 250,
            correct_chars: 245,
            errors: 5,
            raw_keystrokes: 250,
            chars_per_minute: 250.0,
            error_rate: 5.0,
        };

        assert_eq!(stats.performance_grade(), PerformanceGrade::Excellent);
        assert_eq!(stats.accuracy_percent(), 98);
        assert_eq!(stats.wpm_int(), 50);
    }

    #[test]
    fn test_time_formatting() {
        let stats = LiveStatistics {
            elapsed: Duration::from_secs(125), // 2 minutes, 5 seconds
            wpm: 0.0,
            net_wpm: 0.0,
            accuracy: 0.0,
            total_chars: 0,
            correct_chars: 0,
            errors: 0,
            raw_keystrokes: 0,
            chars_per_minute: 0.0,
            error_rate: 0.0,
        };

        assert_eq!(stats.format_time(), "02:05");
    }
}
