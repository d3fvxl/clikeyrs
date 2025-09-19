//! Performance monitoring and optimization utilities for the UI system
//!
//! This module provides comprehensive performance tracking, optimization hints,
//! and resource management tools to ensure smooth UI operation even with
//! complex rendering scenarios.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub mod memory;
pub mod metrics;
pub mod optimization;

pub use memory::*;
pub use metrics::*;
pub use optimization::*;

/// Performance budget configuration for different UI components
#[derive(Debug, Clone)]
pub struct PerformanceBudget {
    /// Maximum frame time for smooth 60fps operation (16.67ms)
    pub target_frame_time: Duration,
    /// Warning threshold for frame time (12ms allows 4ms buffer)
    pub frame_time_warning: Duration,
    /// Maximum memory usage for UI components (in bytes)
    pub max_memory_usage: usize,
    /// Maximum number of render operations per frame
    pub max_render_ops_per_frame: usize,
    /// Maximum event processing time per frame
    pub max_event_processing_time: Duration,
}

impl Default for PerformanceBudget {
    fn default() -> Self {
        Self {
            target_frame_time: Duration::from_micros(16667), // 60 FPS
            frame_time_warning: Duration::from_millis(12),
            max_memory_usage: 50 * 1024 * 1024, // 50MB
            max_render_ops_per_frame: 1000,
            max_event_processing_time: Duration::from_millis(8),
        }
    }
}

/// Performance monitor for tracking UI performance metrics
#[derive(Debug)]
pub struct PerformanceMonitor {
    /// Performance budget configuration
    budget: PerformanceBudget,
    /// Frame timing history (last N frames)
    frame_times: VecDeque<Duration>,
    /// Current frame start time
    current_frame_start: Option<Instant>,
    /// Render operation counter for current frame
    render_ops_this_frame: usize,
    /// Event processing times
    event_processing_times: VecDeque<Duration>,
    /// Memory usage tracker
    memory_tracker: MemoryTracker,
    /// Performance warnings collected
    warnings: Vec<PerformanceWarning>,
    /// Maximum frame history to keep
    max_frame_history: usize,
}

/// Performance warning types
#[derive(Debug, Clone)]
pub enum PerformanceWarning {
    /// Frame took longer than target time
    SlowFrame {
        actual: Duration,
        target: Duration,
        frame_number: u64,
    },
    /// Memory usage exceeded threshold
    HighMemoryUsage {
        current: usize,
        threshold: usize,
    },
    /// Too many render operations in single frame
    TooManyRenderOps {
        count: usize,
        limit: usize,
    },
    /// Event processing took too long
    SlowEventProcessing {
        duration: Duration,
        limit: Duration,
    },
    /// Resource leak detected
    ResourceLeak {
        resource_type: String,
        leaked_count: usize,
    },
}

impl PerformanceMonitor {
    /// Create a new performance monitor with default budget
    pub fn new() -> Self {
        Self::with_budget(PerformanceBudget::default())
    }

    /// Create performance monitor with custom budget
    pub fn with_budget(budget: PerformanceBudget) -> Self {
        Self {
            budget,
            frame_times: VecDeque::with_capacity(120), // 2 seconds at 60fps
            current_frame_start: None,
            render_ops_this_frame: 0,
            event_processing_times: VecDeque::with_capacity(60),
            memory_tracker: MemoryTracker::new(),
            warnings: Vec::new(),
            max_frame_history: 120,
        }
    }

    /// Start timing a new frame
    pub fn start_frame(&mut self) {
        self.current_frame_start = Some(Instant::now());
        self.render_ops_this_frame = 0;
    }

    /// End frame timing and record metrics
    pub fn end_frame(&mut self) {
        if let Some(start) = self.current_frame_start.take() {
            let frame_time = start.elapsed();

            // Record frame time
            self.frame_times.push_back(frame_time);
            if self.frame_times.len() > self.max_frame_history {
                self.frame_times.pop_front();
            }

            // Check for performance issues
            self.check_frame_performance(frame_time);
        }
    }

    /// Record a render operation
    pub fn record_render_op(&mut self) {
        self.render_ops_this_frame += 1;

        // Check if we're exceeding render budget
        if self.render_ops_this_frame > self.budget.max_render_ops_per_frame {
            self.warnings.push(PerformanceWarning::TooManyRenderOps {
                count: self.render_ops_this_frame,
                limit: self.budget.max_render_ops_per_frame,
            });
        }
    }

    /// Record event processing time
    pub fn record_event_processing(&mut self, duration: Duration) {
        self.event_processing_times.push_back(duration);
        if self.event_processing_times.len() > 60 {
            self.event_processing_times.pop_front();
        }

        // Check if event processing is too slow
        if duration > self.budget.max_event_processing_time {
            self.warnings.push(PerformanceWarning::SlowEventProcessing {
                duration,
                limit: self.budget.max_event_processing_time,
            });
        }
    }

    /// Update memory usage tracking
    pub fn update_memory_usage(&mut self, usage: usize) {
        self.memory_tracker.update_usage(usage);

        if usage > self.budget.max_memory_usage {
            self.warnings.push(PerformanceWarning::HighMemoryUsage {
                current: usage,
                threshold: self.budget.max_memory_usage,
            });
        }
    }

    /// Get current performance metrics
    pub fn metrics(&self) -> PerformanceMetrics {
        let avg_frame_time = if self.frame_times.is_empty() {
            Duration::ZERO
        } else {
            let total: Duration = self.frame_times.iter().sum();
            total / self.frame_times.len() as u32
        };

        let min_frame_time = self.frame_times.iter().min().copied().unwrap_or(Duration::ZERO);
        let max_frame_time = self.frame_times.iter().max().copied().unwrap_or(Duration::ZERO);

        let avg_event_time = if self.event_processing_times.is_empty() {
            Duration::ZERO
        } else {
            let total: Duration = self.event_processing_times.iter().sum();
            total / self.event_processing_times.len() as u32
        };

        PerformanceMetrics {
            avg_frame_time,
            min_frame_time,
            max_frame_time,
            frames_per_second: self.calculate_fps(),
            avg_event_processing_time: avg_event_time,
            memory_usage: self.memory_tracker.current_usage(),
            render_ops_per_frame: self.render_ops_this_frame,
            warnings_count: self.warnings.len(),
        }
    }

    /// Get and clear performance warnings
    pub fn take_warnings(&mut self) -> Vec<PerformanceWarning> {
        std::mem::take(&mut self.warnings)
    }

    /// Check if performance is within acceptable bounds
    pub fn is_performance_acceptable(&self) -> bool {
        let metrics = self.metrics();

        // Check frame time
        if metrics.avg_frame_time > self.budget.target_frame_time {
            return false;
        }

        // Check memory usage
        if metrics.memory_usage > self.budget.max_memory_usage {
            return false;
        }

        // Check for recent warnings
        if !self.warnings.is_empty() {
            return false;
        }

        true
    }

    /// Get performance grade (A-F based on metrics)
    pub fn performance_grade(&self) -> PerformanceGrade {
        let metrics = self.metrics();
        let mut score = 100;

        // Frame time scoring (40 points)
        let frame_time_ratio = metrics.avg_frame_time.as_secs_f64() /
                              self.budget.target_frame_time.as_secs_f64();
        if frame_time_ratio > 1.5 {
            score -= 40;
        } else if frame_time_ratio > 1.2 {
            score -= 25;
        } else if frame_time_ratio > 1.0 {
            score -= 10;
        }

        // Memory usage scoring (30 points)
        let memory_ratio = metrics.memory_usage as f64 / self.budget.max_memory_usage as f64;
        if memory_ratio > 0.9 {
            score -= 30;
        } else if memory_ratio > 0.7 {
            score -= 15;
        } else if memory_ratio > 0.5 {
            score -= 5;
        }

        // Warning penalty (30 points)
        let warning_penalty = (self.warnings.len() * 5).min(30);
        score -= warning_penalty;

        match score {
            90..=100 => PerformanceGrade::A,
            80..=89 => PerformanceGrade::B,
            70..=79 => PerformanceGrade::C,
            60..=69 => PerformanceGrade::D,
            _ => PerformanceGrade::F,
        }
    }

    /// Reset all performance tracking data
    pub fn reset(&mut self) {
        self.frame_times.clear();
        self.event_processing_times.clear();
        self.warnings.clear();
        self.render_ops_this_frame = 0;
        self.current_frame_start = None;
        self.memory_tracker.reset();
    }

    /// Check frame performance and generate warnings
    fn check_frame_performance(&mut self, frame_time: Duration) {
        if frame_time > self.budget.frame_time_warning {
            let frame_number = self.frame_times.len() as u64;
            self.warnings.push(PerformanceWarning::SlowFrame {
                actual: frame_time,
                target: self.budget.target_frame_time,
                frame_number,
            });
        }
    }

    /// Calculate current FPS based on recent frame times
    fn calculate_fps(&self) -> f64 {
        if self.frame_times.is_empty() {
            return 0.0;
        }

        let recent_frames = self.frame_times.iter()
            .rev()
            .take(30) // Use last 30 frames for FPS calculation
            .collect::<Vec<_>>();

        if recent_frames.is_empty() {
            return 0.0;
        }

        let total_time: Duration = recent_frames.iter().copied().sum();
        let avg_frame_time = total_time.as_secs_f64() / recent_frames.len() as f64;

        if avg_frame_time > 0.0 {
            1.0 / avg_frame_time
        } else {
            0.0
        }
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Performance metrics snapshot
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    /// Average frame time over recent history
    pub avg_frame_time: Duration,
    /// Minimum frame time recorded
    pub min_frame_time: Duration,
    /// Maximum frame time recorded
    pub max_frame_time: Duration,
    /// Current frames per second
    pub frames_per_second: f64,
    /// Average event processing time
    pub avg_event_processing_time: Duration,
    /// Current memory usage in bytes
    pub memory_usage: usize,
    /// Render operations in current/last frame
    pub render_ops_per_frame: usize,
    /// Number of active performance warnings
    pub warnings_count: usize,
}

/// Performance grade enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PerformanceGrade {
    A, // Excellent: 90-100
    B, // Good: 80-89
    C, // Average: 70-79
    D, // Poor: 60-69
    F, // Failing: <60
}

impl std::fmt::Display for PerformanceGrade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PerformanceGrade::A => write!(f, "A (Excellent)"),
            PerformanceGrade::B => write!(f, "B (Good)"),
            PerformanceGrade::C => write!(f, "C (Average)"),
            PerformanceGrade::D => write!(f, "D (Poor)"),
            PerformanceGrade::F => write!(f, "F (Failing)"),
        }
    }
}

/// Scoped performance timer for measuring specific operations
pub struct ScopedTimer<'a> {
    monitor: &'a mut PerformanceMonitor,
    start_time: Instant,
    operation_name: String,
}

impl<'a> ScopedTimer<'a> {
    /// Create a new scoped timer
    pub fn new(monitor: &'a mut PerformanceMonitor, operation_name: impl Into<String>) -> Self {
        Self {
            monitor,
            start_time: Instant::now(),
            operation_name: operation_name.into(),
        }
    }
}

impl<'a> Drop for ScopedTimer<'a> {
    fn drop(&mut self) {
        let duration = self.start_time.elapsed();

        // Record different types of operations appropriately
        if self.operation_name.starts_with("event_") {
            self.monitor.record_event_processing(duration);
        }
        // Could extend this for other operation types
    }
}

/// Macro for easy scoped timing
#[macro_export]
macro_rules! time_operation {
    ($monitor:expr, $name:expr, $code:block) => {{
        let _timer = ScopedTimer::new($monitor, $name);
        $code
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_performance_monitor_creation() {
        let monitor = PerformanceMonitor::new();
        assert_eq!(monitor.frame_times.len(), 0);
        assert!(monitor.warnings.is_empty());
    }

    #[test]
    fn test_frame_timing() {
        let mut monitor = PerformanceMonitor::new();

        monitor.start_frame();
        thread::sleep(Duration::from_millis(1));
        monitor.end_frame();

        let metrics = monitor.metrics();
        assert!(metrics.avg_frame_time > Duration::ZERO);
        assert_eq!(monitor.frame_times.len(), 1);
    }

    #[test]
    fn test_performance_warnings() {
        let mut monitor = PerformanceMonitor::new();

        // Simulate slow event processing
        let slow_duration = Duration::from_millis(20);
        monitor.record_event_processing(slow_duration);

        let warnings = monitor.take_warnings();
        assert_eq!(warnings.len(), 1);

        if let PerformanceWarning::SlowEventProcessing { duration, .. } = &warnings[0] {
            assert_eq!(*duration, slow_duration);
        } else {
            panic!("Expected SlowEventProcessing warning");
        }
    }

    #[test]
    fn test_performance_grade() {
        let mut monitor = PerformanceMonitor::new();

        // Simulate good performance
        for _ in 0..10 {
            monitor.start_frame();
            thread::sleep(Duration::from_millis(1));
            monitor.end_frame();
        }

        let grade = monitor.performance_grade();
        assert!(grade >= PerformanceGrade::B); // Should be good with short frame times
    }

    #[test]
    fn test_fps_calculation() {
        let mut monitor = PerformanceMonitor::new();

        // Simulate 60fps (16.67ms per frame)
        for _ in 0..30 {
            monitor.frame_times.push_back(Duration::from_micros(16667));
        }

        let fps = monitor.calculate_fps();
        assert!((fps - 60.0).abs() < 1.0); // Should be close to 60fps
    }

    #[test]
    fn test_render_op_counting() {
        let mut monitor = PerformanceMonitor::new();
        monitor.start_frame();

        // Record many render operations
        for _ in 0..1500 {
            monitor.record_render_op();
        }

        monitor.end_frame();

        let warnings = monitor.take_warnings();
        assert!(!warnings.is_empty());

        // Should have warning about too many render ops
        let has_render_warning = warnings.iter().any(|w| {
            matches!(w, PerformanceWarning::TooManyRenderOps { .. })
        });
        assert!(has_render_warning);
    }

    #[test]
    fn test_scoped_timer() {
        let mut monitor = PerformanceMonitor::new();

        {
            let _timer = ScopedTimer::new(&mut monitor, "event_test");
            thread::sleep(Duration::from_millis(1));
        } // Timer drops here and records timing

        assert!(!monitor.event_processing_times.is_empty());
    }
}
