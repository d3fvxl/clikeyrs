//! Enhanced trait system for UI components following SOLID principles
//!
//! This module defines a comprehensive set of traits that provide clean
//! abstractions for UI components, enabling better testability, modularity,
//! and extensibility while adhering to SOLID design principles.
//!
//! ## Architecture Overview
//!
//! The trait system is organized into several layers:
//!
//! ### Core Traits (Single Responsibility)
//! - [`SessionTrainer`]: Manages training session lifecycle
//! - [`DisplayManager`]: Handles all display-related operations
//! - [`EventHandler`]: Processes input events and user interactions
//!
//! ### Management Traits (Open/Closed Principle)
//! - [`ThemeManager`]: Extensible theme system
//! - [`ConfigurationProvider`]: Configuration management
//! - [`StatisticsTracker`]: Performance metrics tracking
//!
//! ### Rendering System (Interface Segregation)
//! - [`LayoutManager`]: Screen layout calculations
//! - [`Renderer`]: Content rendering operations
//! - [`Animator`]: Animation and transitions
//!
//! ### Extension System (Dependency Inversion)
//! - [`Plugin`]: Extensible functionality
//! - [`ComponentFactory`]: Abstract component creation
//! - [`CompleteTrainer`]: High-level trainer interface
//!
//! ## Usage Patterns
//!
//! ```rust
//! // Basic trainer usage
//! let mut trainer = ModernTerminalTrainer::new()?;
//! trainer.set_theme(Theme::dark())?;
//! let summary = trainer.run_session(&mut session)?;
//!
//! // Component composition
//! let factory = UiFactory::new();
//! let display = factory.create_display_manager()?;
//! let events = factory.create_event_handler()?;
//! ```
//!
//! ## Error Handling
//!
//! All traits use consistent error handling patterns:
//! - Operations that can fail return `Result<T, UiError>`
//! - Critical operations have fallback mechanisms
//! - Resource cleanup is handled automatically

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::theme::Theme;
use crate::Result;
use crossterm::event::Event;
use ratatui::{buffer::Buffer, layout::Rect};
use std::time::Duration;

/// Core trainer trait (Single Responsibility Principle)
///
/// Defines the essential interface for training session management.
/// This trait focuses solely on session orchestration and lifecycle management.
///
/// ## Responsibilities
/// - Session initialization and cleanup
/// - Progress tracking and state management
/// - Session completion and summary generation
///
/// ## Implementation Notes
/// - Implementations should handle all session states gracefully
/// - Error recovery should preserve session data when possible
/// - Resource cleanup must occur even on failure paths
pub trait SessionTrainer {
    /// Run a complete training session
    ///
    /// This method manages the entire lifecycle of a training session:
    /// 1. Initializes the session state
    /// 2. Handles user input and updates
    /// 3. Tracks progress and statistics
    /// 4. Manages completion or cancellation
    /// 5. Generates and returns session summary
    ///
    /// # Arguments
    /// * `session` - Mutable reference to the training session
    ///
    /// # Returns
    /// * `Ok(SessionSummary)` - Complete session results on success
    /// * `Err(...)` - Error details if session fails
    ///
    /// # Example
    /// ```rust
    /// let mut session = TrainingSession::new(content);
    /// let summary = trainer.run_session(&mut session)?;
    /// println!("WPM: {}, Accuracy: {}%", summary.wpm, summary.accuracy);
    /// ```
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary>;
}

/// Display management trait (Single Responsibility Principle)
///
/// Handles all display-related operations independently from session logic.
/// This trait provides a clean abstraction over terminal/screen operations.
///
/// ## Responsibilities
/// - Screen clearing and initialization
/// - Message display with appropriate styling
/// - Display state management
/// - Dimension queries and validation
///
/// ## Thread Safety
/// Implementations should be thread-safe for concurrent access to display operations.
///
/// ## Error Handling
/// All operations return Results to handle terminal/display failures gracefully.
pub trait DisplayManager {
    /// Clear the display completely
    ///
    /// Removes all content from the display and resets cursor position.
    /// Should be idempotent - multiple calls have the same effect as one.
    fn clear(&mut self) -> Result<()>;

    /// Show informational message with neutral styling
    ///
    /// # Arguments
    /// * `message` - Text to display to the user
    fn show_message(&mut self, message: &str) -> Result<()>;

    /// Show error message with error styling (typically red)
    ///
    /// # Arguments
    /// * `error` - Error message to display with appropriate visual emphasis
    fn show_error(&mut self, error: &str) -> Result<()>;

    /// Show success message with success styling (typically green)
    ///
    /// # Arguments
    /// * `message` - Success message to display with positive visual emphasis
    fn show_success(&mut self, message: &str) -> Result<()>;

    /// Show warning message with warning styling (typically yellow)
    ///
    /// # Arguments
    /// * `message` - Warning message to display with cautionary visual emphasis
    fn show_warning(&mut self, message: &str) -> Result<()>;

    /// Get current display dimensions in characters
    ///
    /// # Returns
    /// * `Ok((width, height))` - Display dimensions in character cells
    /// * `Err(...)` - If dimensions cannot be determined
    fn dimensions(&self) -> Result<(u16, u16)>;

    /// Check if display is ready for interaction
    ///
    /// # Returns
    /// * `true` - Display is initialized and ready
    /// * `false` - Display requires initialization or is in error state
    fn is_ready(&self) -> bool;
}

/// Event handling trait (Single Responsibility Principle)
///
/// Dedicated to processing input events and user interactions.
/// Provides both blocking and non-blocking event processing methods.
///
/// ## Event Processing Patterns
/// - **Polling**: Check for events with timeout (non-blocking)
/// - **Blocking**: Wait for specific events (blocking)
/// - **Async**: Check for pending events without consuming them
///
/// ## Performance Considerations
/// - Implementations should use efficient polling mechanisms
/// - Timeouts prevent infinite blocking in edge cases
/// - Event queuing should handle rapid input gracefully
pub trait EventHandler {
    /// Poll for the next event with timeout (non-blocking)
    ///
    /// This method checks for available input events and returns immediately
    /// if no events are available within the timeout period.
    ///
    /// # Arguments
    /// * `timeout` - Maximum time to wait for an event
    ///
    /// # Returns
    /// * `Ok(Some(event))` - Event was received within timeout
    /// * `Ok(None)` - No event received within timeout
    /// * `Err(...)` - Error occurred during event polling
    fn poll_event(&mut self, timeout: Duration) -> Result<Option<Event>>;

    /// Wait for any key press (blocking)
    ///
    /// This method blocks until a key is pressed. Use with caution in
    /// interactive applications as it can freeze the UI.
    ///
    /// # Returns
    /// * `Ok(event)` - Key press event received
    /// * `Err(...)` - Error occurred while waiting
    ///
    /// # Timeout Behavior
    /// Implementations should include reasonable timeouts to prevent infinite blocking.
    fn wait_for_key(&mut self) -> Result<Event>;

    /// Check if there are pending events without consuming them
    ///
    /// This method allows checking for available events without removing
    /// them from the event queue.
    ///
    /// # Returns
    /// * `Ok(true)` - Events are pending
    /// * `Ok(false)` - No events pending
    /// * `Err(...)` - Error checking event status
    fn has_events(&self) -> Result<bool>;
}

/// Theme management trait (Open/Closed Principle)
///
/// Allows for theme extension without modifying existing code.
pub trait ThemeManager: Send + Sync {
    /// Get the current theme
    fn current_theme(&self) -> &Theme;

    /// Set a new theme
    fn set_theme(&mut self, theme: Theme) -> Result<()>;

    /// Load theme by name
    fn load_theme(&mut self, name: &str) -> Result<()>;

    /// Get available theme names
    fn available_themes(&self) -> Vec<String>;

    /// Save current theme configuration
    fn save_theme_config(&self) -> Result<()>;
}

/// Modern trainer trait with enhanced capabilities
///
/// This trait extends the basic functionality with theme support,
/// better error handling, and more granular control over the UI.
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

/// Configuration management trait (Interface Segregation Principle)
///
/// Separated from other concerns to handle only configuration aspects.
pub trait ConfigurationProvider {
    /// Get configuration value by key
    fn get_config<T>(&self, key: &str) -> Result<Option<T>>
    where
        T: serde::de::DeserializeOwned;

    /// Set configuration value
    fn set_config<T>(&mut self, key: &str, value: T) -> Result<()>
    where
        T: serde::Serialize;

    /// Save configuration to disk
    fn save_config(&self) -> Result<()>;

    /// Reload configuration from disk
    fn reload_config(&mut self) -> Result<()>;
}

/// Statistics tracking trait (Single Responsibility Principle)
///
/// Dedicated to tracking and calculating performance metrics.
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

/// Layout management trait (Single Responsibility Principle)
///
/// Handles screen layout calculations and responsive design.
pub trait LayoutManager: Send + Sync {
    /// Calculate layout for given dimensions
    fn calculate_layout(&self, area: Rect) -> Layout;

    /// Check if layout fits in given area
    fn fits_in_area(&self, area: Rect) -> bool;

    /// Get minimum required dimensions
    fn min_dimensions(&self) -> (u16, u16);

    /// Update layout for new dimensions
    fn update_dimensions(&mut self, area: Rect);
}

/// Rendering trait (Interface Segregation Principle)
///
/// Focused solely on rendering operations.
pub trait Renderer: Send + Sync {
    /// Render content to buffer
    fn render(&mut self, area: Rect, buffer: &mut Buffer);

    /// Get render priority (for layered rendering)
    fn priority(&self) -> u8 {
        0
    }

    /// Check if renderer needs update
    fn needs_update(&self) -> bool;

    /// Mark renderer as updated
    fn mark_updated(&mut self);
}

/// Animation trait (Open/Closed Principle)
///
/// Extensible animation system for smooth transitions.
pub trait Animator: Send + Sync {
    /// Update animation state
    fn update(&mut self, delta_time: Duration);

    /// Check if animation is complete
    fn is_complete(&self) -> bool;

    /// Reset animation to start
    fn reset(&mut self);

    /// Get current animation progress (0.0 to 1.0)
    fn progress(&self) -> f32;
}

/// Plugin system trait (Open/Closed Principle)
///
/// Allows extending functionality without modifying core code.
pub trait Plugin: Send + Sync {
    /// Plugin name
    fn name(&self) -> &str;

    /// Plugin version
    fn version(&self) -> &str;

    /// Initialize the plugin
    fn initialize(&mut self) -> Result<()>;

    /// Shutdown the plugin
    fn shutdown(&mut self) -> Result<()>;

    /// Handle plugin-specific events
    fn handle_event(&mut self, event: &Event) -> Result<bool>;
}

/// Complete trainer implementation (Dependency Inversion Principle)
///
/// Depends on abstractions rather than concrete implementations.
pub trait CompleteTrainer: Send + Sync {
    /// Session management
    type SessionHandler: SessionTrainer;

    /// Display operations
    type Display: DisplayManager;

    /// Event processing
    type Events: EventHandler;

    /// Theme management
    type Themes: ThemeManager;

    /// Statistics tracking
    type Stats: StatisticsTracker;

    /// Get session handler
    fn session_handler(&mut self) -> &mut Self::SessionHandler;

    /// Get display manager
    fn display(&mut self) -> &mut Self::Display;

    /// Get event handler
    fn events(&mut self) -> &mut Self::Events;

    /// Get theme manager
    fn themes(&mut self) -> &mut Self::Themes;

    /// Get statistics tracker
    fn stats(&mut self) -> &mut Self::Stats;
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
    /// Calculate words per minute using industry standard formula
    ///
    /// Uses the standard calculation of dividing character count by 5 (average word length)
    /// then dividing by minutes elapsed. Handles edge cases gracefully.
    ///
    /// ## Formula
    /// - **Gross WPM**: `(total_chars / 5) / minutes`
    /// - **Net WPM**: `(correct_chars / 5) / minutes`
    ///
    /// ## Edge Cases
    /// - Zero duration: Returns 0.0 to avoid division by zero
    /// - Very short durations: May produce inflated results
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

    /// Calculate accuracy percentage with bounds checking
    ///
    /// Calculates the percentage of correctly typed characters.
    /// Always returns a value between 0.0 and 100.0.
    ///
    /// ## Formula
    /// `(correct_chars / total_chars) * 100`
    ///
    /// ## Edge Cases
    /// - No characters typed: Returns 100.0 (perfect accuracy)
    /// - More errors than total: Clamps to 0.0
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

    /// Update all calculated fields atomically
    ///
    /// Recalculates all derived statistics from the raw data.
    /// Should be called after updating any raw statistics.
    ///
    /// ## Thread Safety
    /// This method should be called from the same thread that updates
    /// the raw statistics to avoid inconsistent state.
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

/// Factory trait for creating UI components (Abstract Factory Pattern)
pub trait ComponentFactory: Send + Sync {
    /// Create a display manager
    fn create_display_manager(&self) -> Result<Box<dyn DisplayManager>>;

    /// Create an event handler
    fn create_event_handler(&self) -> Result<Box<dyn EventHandler>>;

    /// Create a theme manager
    fn create_theme_manager(&self) -> Result<Box<dyn ThemeManager>>;

    /// Create a statistics tracker
    fn create_statistics_tracker(&self) -> Result<Box<dyn StatisticsTracker>>;

    /// Create a layout manager
    fn create_layout_manager(&self) -> Result<Box<dyn LayoutManager>>;
}

/// Observer trait for event notifications (Observer Pattern)
pub trait Observer<T>: Send + Sync {
    /// Handle notification
    fn notify(&mut self, event: &T);
}

/// Subject trait for event publishing (Observer Pattern)
pub trait Subject<T>: Send + Sync {
    /// Add observer
    fn add_observer(&mut self, observer: Box<dyn Observer<T>>);

    /// Remove observer by index
    fn remove_observer(&mut self, index: usize);

    /// Notify all observers
    fn notify_observers(&mut self, event: &T);
}

/// Command trait for undo/redo functionality (Command Pattern)
pub trait Command: Send + Sync {
    /// Execute the command
    fn execute(&mut self) -> Result<()>;

    /// Undo the command
    fn undo(&mut self) -> Result<()>;

    /// Check if command can be undone
    fn can_undo(&self) -> bool {
        true
    }

    /// Get command description
    fn description(&self) -> &str;
}

/// State machine trait for UI state management (State Pattern)
pub trait State: Send + Sync {
    /// Enter this state
    fn enter(&mut self) -> Result<()>;

    /// Exit this state
    fn exit(&mut self) -> Result<()>;

    /// Handle event in this state
    fn handle_event(&mut self, event: &Event) -> Result<Option<Box<dyn State>>>;

    /// Update state
    fn update(&mut self, delta_time: Duration) -> Result<Option<Box<dyn State>>>;

    /// Get state name
    fn name(&self) -> &str;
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
