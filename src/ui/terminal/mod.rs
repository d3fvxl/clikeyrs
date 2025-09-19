//! Modern terminal trainer implementation using ratatui
//!
//! This module provides a complete rewrite of the terminal UI using modern
//! patterns, ratatui for rendering, and a comprehensive widget system.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::theme::{Theme, ThemeProvider};
use crate::ui::traits::*;
use crate::ui::widgets::centered_rect;
use crate::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
    Terminal,
};
use std::io::{self, Stdout};
use std::time::{Duration, Instant};

pub mod app;
pub mod events;
pub mod layout;
pub mod renderer;

pub use app::AppState;
pub use events::EventHandler;
pub use layout::LayoutManager;
pub use renderer::ModernRenderer;

/// Modern terminal trainer implementation
pub struct ModernTerminalTrainer {
    /// Terminal instance
    terminal: Option<Terminal<CrosstermBackend<Stdout>>>,
    /// Application state
    app_state: AppState,
    /// Event handler
    event_handler: EventHandler,
    /// Theme manager
    theme: Theme,
    /// Layout manager
    layout_manager: LayoutManager,
    /// Statistics tracker
    stats: LiveStatistics,
    /// Whether the trainer is initialized
    initialized: bool,
}

/// Live statistics for real-time display
#[derive(Debug, Clone, Default)]
pub struct LiveStatistics {
    pub chars_typed: usize,
    pub errors: usize,
    pub accuracy: f64,
    pub wpm: f64,
    pub net_wpm: f64,
    pub session_duration: Duration,
    pub chars_per_minute: f64,
    pub current_streak: usize,
    pub best_streak: usize,
}

/// Application states
#[derive(Debug, Clone, PartialEq)]
pub enum TrainerState {
    /// Initial state
    Starting,
    /// Actively typing
    Typing,
    /// Session paused
    Paused,
    /// Session completed
    Completed,
    /// Showing help
    Help,
    /// Error state
    Error(String),
}

impl ModernTerminalTrainer {
    /// Create a new modern terminal trainer
    pub fn new() -> Result<Self> {
        Ok(Self {
            terminal: None,
            app_state: AppState::new(),
            event_handler: EventHandler::new(),
            theme: Theme::default(),
            layout_manager: LayoutManager::new(),
            stats: LiveStatistics::default(),
            initialized: false,
        })
    }

    /// Create trainer with custom theme
    pub fn with_theme(theme: Theme) -> Result<Self> {
        let mut trainer = Self::new()?;
        trainer.theme = theme;
        Ok(trainer)
    }

    /// Initialize the terminal
    fn initialize_terminal(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }

        // Setup terminal
        enable_raw_mode().map_err(|e| crate::Error::Training(format!("Failed to enable raw mode: {}", e)))?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
            .map_err(|e| crate::Error::Training(format!("Failed to setup terminal: {}", e)))?;

        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)
            .map_err(|e| crate::Error::Training(format!("Failed to create terminal: {}", e)))?;

        self.terminal = Some(terminal);
        self.initialized = true;
        Ok(())
    }

    /// Cleanup terminal
    fn cleanup_terminal(&mut self) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }

        if let Some(mut terminal) = self.terminal.take() {
            disable_raw_mode().map_err(|e| crate::Error::Training(format!("Failed to disable raw mode: {}", e)))?;
            execute!(
                terminal.backend_mut(),
                LeaveAlternateScreen,
                DisableMouseCapture
            ).map_err(|e| crate::Error::Training(format!("Failed to cleanup terminal: {}", e)))?;
            terminal.show_cursor().map_err(|e| crate::Error::Training(format!("Failed to show cursor: {}", e)))?;
        }

        self.initialized = false;
        Ok(())
    }

    /// Run the main application loop
    fn run_main_loop(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        let start_time = Instant::now();
        let mut typing_position = 0;
        let mut errors = Vec::new();

        // Start the session first
        session.start()
            .map_err(|e| crate::Error::Training(format!("Failed to start session: {}", e)))?;

        // Get the training content
        let content = if let Ok(Some(block)) = session.next_block() {
            block.text_content()
        } else {
            return Err(crate::Error::Training("No training content available".to_string()));
        };

        let content_chars: Vec<char> = content.chars().collect();

        loop {
            // Handle events
            if let Ok(true) = event::poll(Duration::from_millis(16)) {
                if let Ok(event) = event::read() {
                    match event {
                        Event::Key(KeyEvent { code: KeyCode::Esc, .. }) |
                        Event::Key(KeyEvent { code: KeyCode::Char('c'), modifiers: event::KeyModifiers::CONTROL, .. }) => {
                            break;
                        }
                        Event::Key(KeyEvent { code: KeyCode::Char(ch), .. }) => {
                            if typing_position < content_chars.len() {
                                let expected_char = content_chars[typing_position];
                                let is_correct = ch == expected_char;

                                if !is_correct {
                                    errors.push(typing_position);
                                }

                                typing_position += 1;
                                self.update_statistics(typing_position, &errors, start_time.elapsed());
                            }
                        }
                        Event::Key(KeyEvent { code: KeyCode::Backspace, .. }) => {
                            if typing_position > 0 {
                                typing_position -= 1;
                                // Remove error if it was at this position
                                if let Some(pos) = errors.iter().position(|&x| x == typing_position) {
                                    errors.remove(pos);
                                }
                                self.update_statistics(typing_position, &errors, start_time.elapsed());
                            }
                        }
                        _ => {}
                    }
                }
            }

            // Check if completed
            if typing_position >= content_chars.len() {
                break;
            }

            // Render the UI
            if let Some(ref mut terminal) = self.terminal {
                let theme = self.theme.clone();
                let stats = self.stats.clone();
                terminal.draw(|frame| {
                    Self::render_training_ui_static(
                        frame,
                        &content,
                        typing_position,
                        &errors,
                        &stats,
                        &theme,
                    );
                }).map_err(|e| crate::Error::Training(format!("Failed to render: {}", e)))?;
            }
        }

        // Create session summary
        let final_stats = crate::core::Statistics::new(
            typing_position,
            errors.len(),
            start_time.elapsed(),
            content_chars.len(),
        );

        session.record_block_result(final_stats)
            .map_err(|e| crate::Error::Training(format!("Failed to record result: {}", e)))?;

        Ok(session.complete())
    }

    /// Update live statistics
    fn update_statistics(&mut self, chars_typed: usize, errors: &[usize], duration: Duration) {
        self.stats.chars_typed = chars_typed;
        self.stats.errors = errors.len();
        self.stats.session_duration = duration;

        // Calculate accuracy
        if chars_typed > 0 {
            self.stats.accuracy = ((chars_typed - errors.len()) as f64 / chars_typed as f64) * 100.0;
        } else {
            self.stats.accuracy = 100.0;
        }

        // Calculate WPM
        let minutes = duration.as_secs_f64() / 60.0;
        if minutes > 0.0 {
            self.stats.wpm = (chars_typed as f64 / 5.0) / minutes;
            self.stats.net_wpm = ((chars_typed - errors.len()) as f64 / 5.0) / minutes;
            self.stats.chars_per_minute = chars_typed as f64 / minutes;
        }
    }

    /// Render the training UI (static version to avoid borrow checker issues)
    fn render_training_ui_static(
        frame: &mut ratatui::Frame,
        content: &str,
        typing_position: usize,
        errors: &[usize],
        stats: &LiveStatistics,
        theme: &Theme,
    ) {
        let area = frame.size();

        // Create main layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),      // Title
                Constraint::Min(8),         // Code area
                Constraint::Length(1),      // Progress
                Constraint::Length(5),      // Stats
                Constraint::Length(3),      // Help
            ])
            .split(area);

        // Title
        let title = Paragraph::new("⌨️  CLIKEYRS - Modern Keyboard Trainer")
            .style(theme.typography.headings.title)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.components.borders.focused),
            );
        frame.render_widget(title, chunks[0]);

        // Code display
        Self::render_code_block_static(frame, chunks[1], content, typing_position, errors, theme);

        // Progress bar
        let progress = typing_position as f32 / content.chars().count() as f32;
        let progress_text = format!("Progress: {:.1}%", progress * 100.0);
        let progress_widget = Paragraph::new(progress_text)
            .style(theme.typography.special.info)
            .alignment(Alignment::Center);
        frame.render_widget(progress_widget, chunks[2]);

        // Statistics
        Self::render_statistics_static(frame, chunks[3], stats, theme);

        // Help
        let help_text = "ESC: Exit | Backspace: Correct | Type the code shown above";
        let help_widget = Paragraph::new(help_text)
            .style(theme.typography.special.subtle)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.components.borders.default),
            );
        frame.render_widget(help_widget, chunks[4]);
    }

    /// Render code block with typing feedback (static version)
    fn render_code_block_static(
        frame: &mut ratatui::Frame,
        area: Rect,
        content: &str,
        typing_position: usize,
        errors: &[usize],
        theme: &Theme,
    ) {
        let block = Block::default()
            .title("Training Content")
            .borders(Borders::ALL)
            .border_style(theme.components.borders.default);

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        // Create styled text
        let chars: Vec<char> = content.chars().collect();
        let mut lines = Vec::new();
        let mut current_line = Vec::new();
        let mut char_index = 0;

        for &ch in &chars {
            let style = if char_index < typing_position {
                // Already typed
                if errors.contains(&char_index) {
                    theme.typography.code.error
                } else {
                    theme.typography.code.correct
                }
            } else if char_index == typing_position {
                // Current position
                theme.typography.code.cursor
            } else {
                // Not yet typed
                theme.typography.code.pending
            };

            if ch == '\n' {
                lines.push(Line::from(current_line.clone()));
                current_line.clear();
            } else {
                current_line.push(Span::styled(ch.to_string(), style));
            }

            char_index += 1;
        }

        // Add remaining line if any
        if !current_line.is_empty() {
            lines.push(Line::from(current_line));
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .alignment(Alignment::Left)
            .wrap(ratatui::widgets::Wrap { trim: false });

        frame.render_widget(paragraph, inner_area);
    }

    /// Render statistics panel (static version)
    fn render_statistics_static(frame: &mut ratatui::Frame, area: Rect, stats: &LiveStatistics, theme: &Theme) {
        let block = Block::default()
            .title("Statistics")
            .borders(Borders::ALL)
            .border_style(theme.components.borders.default);

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        // Create statistics layout
        let stats_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(inner_area);

        // Line 1: WPM and Accuracy
        let line1 = format!(
            "WPM: {:.1} | Net WPM: {:.1} | Accuracy: {:.1}%",
            stats.wpm, stats.net_wpm, stats.accuracy
        );
        let wpm_paragraph = Paragraph::new(line1)
            .style(theme.components.stats_panel.values)
            .alignment(Alignment::Center);
        frame.render_widget(wpm_paragraph, stats_chunks[0]);

        // Line 2: Characters and Errors
        let line2 = format!(
            "Characters: {} | Errors: {} | Time: {:.1}s",
            stats.chars_typed,
            stats.errors,
            stats.session_duration.as_secs_f64()
        );
        let chars_paragraph = Paragraph::new(line2)
            .style(theme.components.stats_panel.labels)
            .alignment(Alignment::Center);
        frame.render_widget(chars_paragraph, stats_chunks[1]);

        // Line 3: Performance indicator
        let performance = if stats.accuracy >= 98.0 && stats.net_wpm >= 60.0 {
            "🌟 Excellent!"
        } else if stats.accuracy >= 95.0 && stats.net_wpm >= 40.0 {
            "👍 Good!"
        } else if stats.accuracy >= 90.0 && stats.net_wpm >= 30.0 {
            "👌 Average"
        } else {
            "📈 Keep practicing!"
        };
        let perf_paragraph = Paragraph::new(performance)
            .style(theme.typography.special.success)
            .alignment(Alignment::Center);
        frame.render_widget(perf_paragraph, stats_chunks[2]);
    }
}

impl crate::ui::Trainer for ModernTerminalTrainer {
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        // Initialize terminal
        self.initialize_terminal()?;

        // Ensure cleanup happens
        let result = self.run_main_loop(session);
        let _ = self.cleanup_terminal();
        result
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        self.initialize_terminal()?;

        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(|frame| {
                let area = frame.size();
                let popup_area = centered_rect(60, 30, area);

                // Clear background
                frame.render_widget(Clear, popup_area);

                // Create message box
                let block = Block::default()
                    .title("Message")
                    .borders(Borders::ALL)
                    .border_style(self.theme.components.borders.focused);

                let paragraph = Paragraph::new(message)
                    .style(self.theme.typography.special.info)
                    .alignment(Alignment::Center)
                    .block(block);

                frame.render_widget(paragraph, popup_area);
            }).map_err(|e| crate::Error::Training(format!("Failed to render message: {}", e)))?;

            // Wait for user input
            loop {
                if let Ok(Event::Key(_)) = event::read() {
                    break;
                }
            }
        }

        let _ = self.cleanup_terminal();
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        self.initialize_terminal()?;

        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(|frame| {
                let area = frame.size();
                let popup_area = centered_rect(60, 30, area);

                // Clear background
                frame.render_widget(Clear, popup_area);

                // Create error box
                let block = Block::default()
                    .title("Error")
                    .borders(Borders::ALL)
                    .border_style(self.theme.components.borders.error);

                let paragraph = Paragraph::new(format!("❌ {}", error))
                    .style(self.theme.typography.special.error)
                    .alignment(Alignment::Center)
                    .block(block);

                frame.render_widget(paragraph, popup_area);
            }).map_err(|e| crate::Error::Training(format!("Failed to render error: {}", e)))?;

            // Wait for user input
            loop {
                if let Ok(Event::Key(_)) = event::read() {
                    break;
                }
            }
        }

        let _ = self.cleanup_terminal();
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        if let Some(ref mut terminal) = self.terminal {
            terminal.clear().map_err(|e| crate::Error::Training(format!("Failed to clear: {}", e)))?;
        }
        Ok(())
    }
}

impl ModernTrainer for ModernTerminalTrainer {
    fn set_theme(&mut self, theme: Theme) -> Result<()> {
        self.theme = theme;
        Ok(())
    }

    fn get_theme(&self) -> &Theme {
        &self.theme
    }

    fn show_success(&mut self, message: &str) -> Result<()> {
        self.initialize_terminal()?;

        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(|frame| {
                let area = frame.size();
                let popup_area = centered_rect(60, 30, area);

                frame.render_widget(Clear, popup_area);

                let block = Block::default()
                    .title("Success")
                    .borders(Borders::ALL)
                    .border_style(self.theme.components.borders.success);

                let paragraph = Paragraph::new(format!("✅ {}", message))
                    .style(self.theme.typography.special.success)
                    .alignment(Alignment::Center)
                    .block(block);

                frame.render_widget(paragraph, popup_area);
            }).map_err(|e| crate::Error::Training(format!("Failed to render success: {}", e)))?;

            loop {
                if let Ok(Event::Key(_)) = event::read() {
                    break;
                }
            }
        }

        let _ = self.cleanup_terminal();
        Ok(())
    }

    fn show_warning(&mut self, message: &str) -> Result<()> {
        self.initialize_terminal()?;

        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(|frame| {
                let area = frame.size();
                let popup_area = centered_rect(60, 30, area);

                frame.render_widget(Clear, popup_area);

                let block = Block::default()
                    .title("Warning")
                    .borders(Borders::ALL)
                    .border_style(self.theme.components.borders.default);

                let paragraph = Paragraph::new(format!("⚠️ {}", message))
                    .style(self.theme.typography.special.warning)
                    .alignment(Alignment::Center)
                    .block(block);

                frame.render_widget(paragraph, popup_area);
            }).map_err(|e| crate::Error::Training(format!("Failed to render warning: {}", e)))?;

            loop {
                if let Ok(Event::Key(_)) = event::read() {
                    break;
                }
            }
        }

        let _ = self.cleanup_terminal();
        Ok(())
    }

    fn get_dimensions(&self) -> Result<(u16, u16)> {
        if let Some(ref terminal) = self.terminal {
            let size = terminal.size().map_err(|e| crate::Error::Training(format!("Failed to get dimensions: {}", e)))?;
            Ok((size.width, size.height))
        } else {
            crossterm::terminal::size().map_err(|e| crate::Error::Training(format!("Failed to get terminal size: {}", e)))
        }
    }

    fn is_initialized(&self) -> bool {
        self.initialized
    }
}

impl Drop for ModernTerminalTrainer {
    fn drop(&mut self) {
        let _ = self.cleanup_terminal();
    }
}
