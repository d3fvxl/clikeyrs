//! Application state management for the terminal UI
//!
//! Provides centralized state management following the single responsibility
//! principle and enabling clean state transitions and event handling.


use std::time::{Duration, Instant};

/// Application state manager
#[derive(Debug, Clone)]
pub struct AppState {
    /// Current application state
    current_state: State,
    /// Previous state (for rollback)
    previous_state: Option<State>,
    /// State transition timestamp
    state_changed_at: Instant,
    /// Whether the application should quit
    should_quit: bool,
    /// Current error message (if any)
    error_message: Option<String>,
    /// Session start time
    session_start: Option<Instant>,
    /// Pause start time
    pause_start: Option<Instant>,
    /// Total pause duration
    total_pause_duration: Duration,
}

/// Application states
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// Initial startup state
    Initializing,
    /// Ready to start training
    Ready,
    /// Currently typing
    Typing,
    /// Session paused
    Paused,
    /// Showing completion screen
    Completed,
    /// Showing help screen
    Help,
    /// Showing settings screen
    Settings,
    /// Error state
    Error,
    /// Shutting down
    Quitting,
}

impl AppState {
    /// Create a new application state
    pub fn new() -> Self {
        Self {
            current_state: State::Initializing,
            previous_state: None,
            state_changed_at: Instant::now(),
            should_quit: false,
            error_message: None,
            session_start: None,
            pause_start: None,
            total_pause_duration: Duration::ZERO,
        }
    }

    /// Get the current state
    pub fn current_state(&self) -> &State {
        &self.current_state
    }

    /// Get the previous state
    pub fn previous_state(&self) -> Option<&State> {
        self.previous_state.as_ref()
    }

    /// Transition to a new state
    pub fn transition_to(&mut self, new_state: State) -> bool {
        if self.can_transition_to(&new_state) {
            self.previous_state = Some(self.current_state.clone());
            self.current_state = new_state;
            self.state_changed_at = Instant::now();

            // Handle special state transitions
            match &self.current_state {
                State::Typing => {
                    if self.session_start.is_none() {
                        self.session_start = Some(Instant::now());
                    }
                    // Resume from pause
                    if let Some(pause_start) = self.pause_start.take() {
                        self.total_pause_duration += pause_start.elapsed();
                    }
                }
                State::Paused => {
                    self.pause_start = Some(Instant::now());
                }
                State::Completed | State::Error | State::Quitting => {
                    // End pause if active
                    if let Some(pause_start) = self.pause_start.take() {
                        self.total_pause_duration += pause_start.elapsed();
                    }
                }
                _ => {}
            }

            true
        } else {
            false
        }
    }

    /// Check if we can transition to the given state
    pub fn can_transition_to(&self, new_state: &State) -> bool {
        use State::*;

        match (&self.current_state, new_state) {
            // From Initializing
            (Initializing, Ready) => true,
            (Initializing, Error) => true,

            // From Ready
            (Ready, Typing) => true,
            (Ready, Settings) => true,
            (Ready, Help) => true,
            (Ready, Quitting) => true,
            (Ready, Error) => true,

            // From Typing
            (Typing, Paused) => true,
            (Typing, Completed) => true,
            (Typing, Help) => true,
            (Typing, Quitting) => true,
            (Typing, Error) => true,

            // From Paused
            (Paused, Typing) => true,
            (Paused, Ready) => true,
            (Paused, Completed) => true,
            (Paused, Help) => true,
            (Paused, Quitting) => true,
            (Paused, Error) => true,

            // From Completed
            (Completed, Ready) => true,
            (Completed, Quitting) => true,

            // From Help
            (Help, _) => {
                // Can return to any previous state from help
                if let Some(prev) = &self.previous_state {
                    new_state == prev
                } else {
                    matches!(new_state, Ready | Quitting)
                }
            }

            // From Settings
            (Settings, Ready) => true,
            (Settings, Quitting) => true,

            // From Error
            (Error, Ready) => true,
            (Error, Quitting) => true,

            // To Quitting is always allowed
            (_, Quitting) => true,

            // To Error is always allowed
            (_, Error) => true,

            _ => false,
        }
    }

    /// Go back to the previous state
    pub fn go_back(&mut self) -> bool {
        if let Some(prev_state) = self.previous_state.clone() {
            self.transition_to(prev_state)
        } else {
            false
        }
    }

    /// Set the quit flag
    pub fn set_should_quit(&mut self, should_quit: bool) {
        self.should_quit = should_quit;
        if should_quit {
            self.transition_to(State::Quitting);
        }
    }

    /// Check if the application should quit
    pub fn should_quit(&self) -> bool {
        self.should_quit || matches!(self.current_state, State::Quitting)
    }

    /// Set an error message and transition to error state
    pub fn set_error(&mut self, message: String) {
        self.error_message = Some(message);
        self.transition_to(State::Error);
    }

    /// Get the current error message
    pub fn error_message(&self) -> Option<&str> {
        self.error_message.as_deref()
    }

    /// Clear the error message
    pub fn clear_error(&mut self) {
        self.error_message = None;
    }

    /// Get the time in current state
    pub fn time_in_current_state(&self) -> Duration {
        self.state_changed_at.elapsed()
    }

    /// Get the active session duration (excluding pauses)
    pub fn active_session_duration(&self) -> Duration {
        if let Some(start) = self.session_start {
            let total_duration = start.elapsed();
            let pause_duration = self.total_pause_duration +
                self.pause_start.map_or(Duration::ZERO, |p| p.elapsed());
            total_duration.saturating_sub(pause_duration)
        } else {
            Duration::ZERO
        }
    }

    /// Get the total session duration (including pauses)
    pub fn total_session_duration(&self) -> Duration {
        self.session_start.map_or(Duration::ZERO, |start| start.elapsed())
    }

    /// Reset session timing
    pub fn reset_session(&mut self) {
        self.session_start = None;
        self.pause_start = None;
        self.total_pause_duration = Duration::ZERO;
    }

    /// Check if currently in a typing state
    pub fn is_typing(&self) -> bool {
        matches!(self.current_state, State::Typing)
    }

    /// Check if currently paused
    pub fn is_paused(&self) -> bool {
        matches!(self.current_state, State::Paused)
    }

    /// Check if session is active (typing or paused)
    pub fn is_session_active(&self) -> bool {
        matches!(self.current_state, State::Typing | State::Paused)
    }

    /// Check if in an error state
    pub fn is_error(&self) -> bool {
        matches!(self.current_state, State::Error)
    }

    /// Get state description for UI display
    pub fn state_description(&self) -> &'static str {
        match self.current_state {
            State::Initializing => "Initializing...",
            State::Ready => "Ready to start",
            State::Typing => "Typing in progress",
            State::Paused => "Session paused",
            State::Completed => "Session completed",
            State::Help => "Help screen",
            State::Settings => "Settings",
            State::Error => "Error occurred",
            State::Quitting => "Shutting down...",
        }
    }

    /// Get state emoji for visual feedback
    pub fn state_emoji(&self) -> &'static str {
        match self.current_state {
            State::Initializing => "🔄",
            State::Ready => "✅",
            State::Typing => "⌨️",
            State::Paused => "⏸️",
            State::Completed => "🎉",
            State::Help => "❓",
            State::Settings => "⚙️",
            State::Error => "❌",
            State::Quitting => "👋",
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// State transition event for observers
#[derive(Debug, Clone)]
pub struct StateTransition {
    pub from: State,
    pub to: State,
    pub timestamp: Instant,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        assert_eq!(state.current_state(), &State::Initializing);
        assert_eq!(state.previous_state(), None);
        assert!(!state.should_quit());
        assert!(!state.is_typing());
        assert!(!state.is_paused());
    }

    #[test]
    fn test_valid_transitions() {
        let mut state = AppState::new();

        // Initializing -> Ready
        assert!(state.transition_to(State::Ready));
        assert_eq!(state.current_state(), &State::Ready);
        assert_eq!(state.previous_state(), Some(&State::Initializing));

        // Ready -> Typing
        assert!(state.transition_to(State::Typing));
        assert_eq!(state.current_state(), &State::Typing);
        assert!(state.is_typing());

        // Typing -> Paused
        assert!(state.transition_to(State::Paused));
        assert_eq!(state.current_state(), &State::Paused);
        assert!(state.is_paused());

        // Paused -> Typing
        assert!(state.transition_to(State::Typing));
        assert_eq!(state.current_state(), &State::Typing);
    }

    #[test]
    fn test_invalid_transitions() {
        let mut state = AppState::new();

        // Can't go directly from Initializing to Typing
        assert!(!state.transition_to(State::Typing));
        assert_eq!(state.current_state(), &State::Initializing);

        // Can't go from Initializing to Completed
        assert!(!state.transition_to(State::Completed));
        assert_eq!(state.current_state(), &State::Initializing);
    }

    #[test]
    fn test_error_state() {
        let mut state = AppState::new();
        state.set_error("Test error".to_string());

        assert_eq!(state.current_state(), &State::Error);
        assert_eq!(state.error_message(), Some("Test error"));
        assert!(state.is_error());

        state.clear_error();
        assert_eq!(state.error_message(), None);
    }

    #[test]
    fn test_quit_flag() {
        let mut state = AppState::new();
        state.set_should_quit(true);

        assert!(state.should_quit());
        assert_eq!(state.current_state(), &State::Quitting);
    }

    #[test]
    fn test_go_back() {
        let mut state = AppState::new();

        // Transition through states
        state.transition_to(State::Ready);
        state.transition_to(State::Help);

        // Go back should return to Ready
        assert!(state.go_back());
        assert_eq!(state.current_state(), &State::Ready);
    }

    #[test]
    fn test_session_timing() {
        let mut state = AppState::new();

        // No session initially
        assert_eq!(state.active_session_duration(), Duration::ZERO);
        assert_eq!(state.total_session_duration(), Duration::ZERO);

        // Start typing
        state.transition_to(State::Ready);
        state.transition_to(State::Typing);

        // Should have session start time
        assert!(state.session_start.is_some());

        // Add small delay to ensure measurable duration
        std::thread::sleep(Duration::from_millis(1));
        assert!(state.active_session_duration() > Duration::ZERO);

        // Pause and check timing
        std::thread::sleep(Duration::from_millis(10));
        state.transition_to(State::Paused);
        let duration_before_pause = state.active_session_duration();

        std::thread::sleep(Duration::from_millis(10));
        let duration_during_pause = state.active_session_duration();

        // Active duration should not increase during pause (allow small timing differences)
        let diff = if duration_during_pause > duration_before_pause {
            duration_during_pause - duration_before_pause
        } else {
            duration_before_pause - duration_during_pause
        };
        assert!(diff < std::time::Duration::from_millis(1), "Duration difference too large: {:?}", diff);

        // But total duration should continue
        assert!(state.total_session_duration() > duration_during_pause);
    }

    #[test]
    fn test_state_descriptions() {
        let state = AppState::new();
        assert_eq!(state.state_description(), "Initializing...");
        assert_eq!(state.state_emoji(), "🔄");
    }

    #[test]
    fn test_session_flags() {
        let mut state = AppState::new();

        assert!(!state.is_session_active());

        state.transition_to(State::Ready);
        assert!(!state.is_session_active());

        state.transition_to(State::Typing);
        assert!(state.is_session_active());
        assert!(state.is_typing());

        state.transition_to(State::Paused);
        assert!(state.is_session_active());
        assert!(state.is_paused());

        // Transition from Paused to Completed should succeed
        assert!(state.transition_to(State::Completed));
        assert_eq!(state.current_state(), &State::Completed);
        assert!(!state.is_session_active());
    }
}
