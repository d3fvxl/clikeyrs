//! Simplified trait system for UI components
//!
//! This module defines essential traits for UI components following
//! SOLID principles while avoiding over-abstraction.
//!
//! ## Core Traits
//! - [`DisplayManager`]: Handles display operations
//! - [`EventHandler`]: Processes input events
//! - [`StatisticsTracker`]: Performance metrics tracking
//! - [`ModernTrainer`]: Enhanced trainer interface

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::theme::Theme;
use crate::Result;
use crossterm::event::Event;
use ratatui::{buffer::Buffer, layout::Rect};
use std::time::Duration;

/// Core trainer trait for training session management
pub trait SessionTrainer {
    /// Run a complete training session
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary>;
}

/// Display management trait for terminal operations
pub trait DisplayManager {
    /// Clear the display
    fn clear(&mut self) -> Result<()>;

    /// Show informational message
    fn show_message(&mut self, message: &str) -> Result<()>;

    /// Show error message
    fn show_error(&mut self, error: &str) -> Result<()>;

    /// Show success message
    fn show_success(&mut self, message: &str) -> Result<()>;

    /// Show warning message
    fn show_warning(&mut self, message: &str) -> Result<()>;

    /// Get current display dimensions
    fn dimensions(&self) -> Result<(u16, u16)>;

    /// Check if display is ready
    fn is_ready(&self) -> bool;
}

/// Event handling trait for processing input events
pub trait EventHandler {
    /// Poll for the next event with timeout
    fn poll_event(&mut self, timeout: Duration) -> Result<Option<Event>>;

    /// Wait for any key press
    fn wait_for_key(&mut self) -> Result<Event>;

    /// Check if there are pending events
    fn has_events(&self) -> Result<bool>;
}



/// Modern trainer trait with enhanced capabilities
pub trait ModernTrainer: Send + Sync {
    /// Set the active theme
    fn set_theme(&mut self, theme: Theme) -> Result<()>;

    /// Get the current theme
    fn get_theme(&self) -> &Theme;

    /// Show success message with appropriate styling
    fn show_success(&mut self, message: &str) -> Result<()>;

    /// Show warning message
    fn show_warning(&mut self, message: &str) -> Result<()>;

    /// Get terminal dimensions
    fn get_dimensions(&self) -> Result<(u16, u16)>;

    /// Check if the trainer is properly initialized
    fn is_initialized(&self) -> bool;
}



/// Statistics tracking trait
pub trait StatisticsTracker: Send + Sync {
    /// Start tracking a new session
    fn start_session(&mut self);

    /// Record a correct character
    fn record_correct(&mut self);

    /// Record an error
    fn record_error(&mut self);

    /// Record a correction (backspace)
    fn record_correction(&mut self);

    /// Get current session statistics
    fn current_stats(&self) -> SessionStats;

    /// Reset all statistics
    fn reset(&mut self);

    /// Get session duration
    fn session_duration(&self) -> Duration;
}



/// Session statistics data structure
#[derive(Debug, Clone, Default)]
pub struct SessionStats {
    /// Characters typed correctly
    pub correct_chars: usize,

    /// Total characters typed (including errors)
    pub total_chars: usize,

    /// Number of errors made
    pub errors: usize,

    /// Number of corrections (backspaces)
    pub corrections: usize,

    /// Session duration
    pub duration: Duration,

    /// Words per minute (gross)
    pub wpm: f64,

    /// Words per minute (net, accounting for errors)
    pub net_wpm: f64,

    /// Accuracy percentage
    pub accuracy: f64,
}

impl SessionStats {
    /// Calculate words per minute
    pub fn calculate_wpm(&mut self) {
        let minutes = self.duration.as_secs_f64() / 60.0;
        if minutes > 0.0 {
            // Standard WPM calculation: chars / 5 / minutes
            self.wpm = (self.total_chars as f64 / 5.0) / minutes;
            self.net_wpm = (self.correct_chars as f64 / 5.0) / minutes;

            // Clamp to reasonable maximums to handle very short durations
            self.wpm = self.wpm.min(1000.0);
            self.net_wpm = self.net_wpm.min(1000.0);
        } else {
            self.wpm = 0.0;
            self.net_wpm = 0.0;
        }
    }

    /// Calculate accuracy percentage
    pub fn calculate_accuracy(&mut self) {
        if self.total_chars > 0 {
            let accuracy = (self.correct_chars as f64 / self.total_chars as f64) * 100.0;
            // Clamp between 0.0 and 100.0
            self.accuracy = accuracy.clamp(0.0, 100.0);
        } else {
            // Perfect accuracy if no characters typed yet
            self.accuracy = 100.0;
        }
    }

    /// Update all calculated fields
    pub fn update_calculations(&mut self) {
        self.calculate_wpm();
        self.calculate_accuracy();

        // Ensure consistency invariants
        debug_assert!(self.correct_chars <= self.total_chars);
        debug_assert!(self.accuracy >= 0.0 && self.accuracy <= 100.0);
        debug_assert!(self.net_wpm <= self.wpm);
    }
}

/// Layout information structure
#[derive(Debug, Clone)]
pub struct Layout {
    /// Main content area
    pub content: Rect,

    /// Title/header area
    pub header: Rect,

    /// Status/footer area
    pub footer: Rect,

    /// Statistics panel area
    pub stats: Rect,

    /// Progress indicator area
    pub progress: Rect,
}

impl Layout {
    /// Create a new layout for the given area
    pub fn new(area: Rect) -> Self {
        // Calculate areas based on percentage splits
        let header_height = 3;
        let footer_height = 3;
        let stats_height = 5;

        let remaining_height = area.height.saturating_sub(header_height + footer_height);
        let content_height = remaining_height.saturating_sub(stats_height + 1); // +1 for progress

        Self {
            header: Rect::new(area.x, area.y, area.width, header_height),
            content: Rect::new(
                area.x,
                area.y + header_height,
                area.width,
                content_height,
            ),
            progress: Rect::new(
                area.x,
                area.y + header_height + content_height,
                area.width,
                1,
            ),
            stats: Rect::new(
                area.x,
                area.y + header_height + content_height + 1,
                area.width,
                stats_height,
            ),
            footer: Rect::new(
                area.x,
                area.y + area.height.saturating_sub(footer_height),
                area.width,
                footer_height,
            ),
        }
    }

    /// Check if layout has sufficient space
    pub fn is_valid(&self) -> bool {
        self.content.height >= 5 && self.content.width >= 20
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_stats_calculations() {
        let mut stats = SessionStats {
            correct_chars: 100,
            total_chars: 110,
            duration: Duration::from_secs(60),
            ..Default::default()
        };

        stats.update_calculations();

        // WPM calculation: (chars / 5) / minutes
        assert!((stats.wpm - 22.0).abs() < 0.1); // 110/5 = 22
        assert!((stats.net_wpm - 20.0).abs() < 0.1); // 100/5 = 20

        // Accuracy: correct/total * 100
        assert!((stats.accuracy - 90.909).abs() < 0.1); // 100/110 * 100
    }

    #[test]
    fn test_layout_creation() {
        let area = Rect::new(0, 0, 80, 24);
        let layout = Layout::new(area);

        assert_eq!(layout.header.height, 3);
        assert_eq!(layout.footer.height, 3);
        assert_eq!(layout.stats.height, 5);
        assert_eq!(layout.progress.height, 1);
        assert!(layout.is_valid());
    }

    #[test]
    fn test_layout_validation() {
        let small_area = Rect::new(0, 0, 10, 5);
        let layout = Layout::new(small_area);
        assert!(!layout.is_valid());

        let good_area = Rect::new(0, 0, 80, 24);
        let layout = Layout::new(good_area);
        assert!(layout.is_valid());
    }
}
