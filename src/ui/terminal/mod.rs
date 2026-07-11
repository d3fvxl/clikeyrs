//! Modern terminal trainer implementation using ratatui
//!
//! This module provides a complete rewrite of the terminal UI using modern
//! patterns, ratatui for rendering, and a comprehensive widget system.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::theme::Theme;
use crate::ui::traits::*;

use crate::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::Paragraph,
    Terminal,
};
use std::io::{self, Stdout};
use std::time::{Duration, Instant};

pub mod app;
pub mod events;
pub mod layout;

pub use app::AppState;
pub use events::EventHandler;
pub use layout::LayoutManager;

/// Block completion result
#[derive(Debug)]
enum BlockResult {
    Completed { stats: crate::core::Statistics },
    UserExit,
}

/// Modern terminal trainer implementation
pub struct ModernTerminalTrainer {
    /// Terminal instance
    terminal: Option<Terminal<CrosstermBackend<Stdout>>>,
    /// Theme manager
    theme: Theme,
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
            theme: Theme::default(),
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
        enable_raw_mode()
            .map_err(|e| crate::Error::Training(format!("Failed to enable raw mode: {}", e)))?;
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
            disable_raw_mode().map_err(|e| {
                crate::Error::Training(format!("Failed to disable raw mode: {}", e))
            })?;
            execute!(
                terminal.backend_mut(),
                LeaveAlternateScreen,
                DisableMouseCapture
            )
            .map_err(|e| crate::Error::Training(format!("Failed to cleanup terminal: {}", e)))?;
            terminal
                .show_cursor()
                .map_err(|e| crate::Error::Training(format!("Failed to show cursor: {}", e)))?;
        }

        self.initialized = false;
        Ok(())
    }

    /// Run the main application loop
    fn run_main_loop(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        let session_start_time = Instant::now();

        // Start the session first
        session
            .start()
            .map_err(|e| crate::Error::Training(format!("Failed to start session: {}", e)))?;

        // Main session loop - continue until all blocks are completed or user exits
        while let Some(content) = session.current_block().map(|block| block.text_content()) {
            // Run the current block
            let block_result = self.run_block_loop(&content, session_start_time)?;

            match block_result {
                BlockResult::Completed { stats, .. } => {
                    // Record the block result
                    session.record_block_result(stats).map_err(|e| {
                        crate::Error::Training(format!("Failed to record result: {}", e))
                    })?;

                    // Move to the next block instantly without showing popup
                    if session
                        .next_block()
                        .map_err(|e| {
                            crate::Error::Training(format!("Failed to get next block: {}", e))
                        })?
                        .is_none()
                    {
                        // No more blocks - session complete
                        break;
                    }
                    // Continue with next block - timer will start on first input
                }
                BlockResult::UserExit => {
                    // User chose to exit - end session
                    break;
                }
            }
        }

        Ok(session.complete())
    }

    /// Run a single block training loop
    fn run_block_loop(
        &mut self,
        content: &str,
        _session_start_time: Instant,
    ) -> Result<BlockResult> {
        let mut block_start_time: Option<Instant> = None; // Timer starts on first input
        let mut typing_position = 0;
        let mut errors = Vec::new();
        let content_chars: Vec<char> = content.chars().collect();

        loop {
            // Handle events
            if let Ok(true) = event::poll(Duration::from_millis(16)) {
                if let Ok(event) = event::read() {
                    match event {
                        Event::Key(KeyEvent {
                            code: KeyCode::Esc, ..
                        })
                        | Event::Key(KeyEvent {
                            code: KeyCode::Char('c'),
                            modifiers: event::KeyModifiers::CONTROL,
                            ..
                        }) => {
                            return Ok(BlockResult::UserExit);
                        }
                        Event::Key(KeyEvent {
                            code: KeyCode::Char(ch),
                            ..
                        }) if typing_position < content_chars.len() => {
                            // Start timer on first input
                            if block_start_time.is_none() {
                                block_start_time = Some(Instant::now());
                            }

                            let expected_char = content_chars[typing_position];
                            let is_correct = ch == expected_char;

                            if !is_correct {
                                errors.push(typing_position);
                            }

                            typing_position += 1;

                            // Update statistics with block time if started, otherwise use zero duration
                            let duration = block_start_time
                                .map(|start| start.elapsed())
                                .unwrap_or_default();
                            self.update_statistics(typing_position, &errors, duration);
                        }
                        Event::Key(KeyEvent {
                            code: KeyCode::Tab, ..
                        }) if typing_position < content_chars.len() => {
                            // Start timer on first input
                            if block_start_time.is_none() {
                                block_start_time = Some(Instant::now());
                            }

                            // TAB should be treated as 4 spaces
                            let mut spaces_matched = 0;

                            // Check up to 4 characters ahead for spaces
                            for i in 0..4 {
                                if typing_position + i < content_chars.len() {
                                    if content_chars[typing_position + i] == ' ' {
                                        spaces_matched += 1;
                                    } else {
                                        break;
                                    }
                                } else {
                                    break;
                                }
                            }

                            // If no spaces found, this is an error
                            if spaces_matched == 0 {
                                errors.push(typing_position);
                                typing_position += 1; // Still advance position to avoid being stuck
                            } else {
                                // Advance by the number of spaces matched
                                typing_position += spaces_matched;
                            }

                            // Update statistics with block time if started, otherwise use zero duration
                            let duration = block_start_time
                                .map(|start| start.elapsed())
                                .unwrap_or_default();
                            self.update_statistics(typing_position, &errors, duration);
                        }
                        Event::Key(KeyEvent {
                            code: KeyCode::Enter,
                            ..
                        }) if typing_position < content_chars.len() => {
                            // Start timer on first input
                            if block_start_time.is_none() {
                                block_start_time = Some(Instant::now());
                            }

                            let expected_char = content_chars[typing_position];
                            let is_correct = expected_char == '\n';

                            if !is_correct {
                                errors.push(typing_position);
                            }

                            typing_position += 1;

                            // Update statistics with block time if started, otherwise use zero duration
                            let duration = block_start_time
                                .map(|start| start.elapsed())
                                .unwrap_or_default();
                            self.update_statistics(typing_position, &errors, duration);
                        }
                        Event::Key(KeyEvent {
                            code: KeyCode::Backspace,
                            ..
                        }) if typing_position > 0 => {
                            typing_position -= 1;
                            // Remove error if it was at this position
                            if let Some(pos) = errors.iter().position(|&x| x == typing_position) {
                                errors.remove(pos);
                            }

                            // Update statistics with block time if started, otherwise use zero duration
                            let duration = block_start_time
                                .map(|start| start.elapsed())
                                .unwrap_or_default();
                            self.update_statistics(typing_position, &errors, duration);
                        }
                        _ => {}
                    }
                }
            }

            // Check if block is completed
            if typing_position >= content_chars.len() {
                // Block completed - create statistics and return
                let duration = block_start_time
                    .map(|start| start.elapsed())
                    .unwrap_or_default();
                let final_stats = crate::core::Statistics::new(
                    typing_position,
                    errors.len(),
                    duration,
                    content_chars.len(),
                );

                return Ok(BlockResult::Completed { stats: final_stats });
            }

            // Render the UI
            if let Some(ref mut terminal) = self.terminal {
                let theme = self.theme.clone();
                let stats = self.stats.clone();
                terminal
                    .draw(|frame| {
                        Self::render_training_ui_static(
                            frame,
                            content,
                            typing_position,
                            &errors,
                            &stats,
                            &theme,
                        );
                    })
                    .map_err(|e| crate::Error::Training(format!("Failed to render: {}", e)))?;
            }
        }
    }

    /// Update live statistics
    fn update_statistics(&mut self, chars_typed: usize, errors: &[usize], duration: Duration) {
        self.stats.chars_typed = chars_typed;
        self.stats.errors = errors.len();
        self.stats.session_duration = duration;

        // Calculate accuracy
        if chars_typed > 0 {
            self.stats.accuracy =
                ((chars_typed - errors.len()) as f64 / chars_typed as f64) * 100.0;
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
        Self::render_training_ui_with_block_info(
            frame,
            content,
            typing_position,
            errors,
            stats,
            theme,
            None,
            None,
        )
    }

    /// Render the training UI with block information
    #[allow(clippy::too_many_arguments)]
    fn render_training_ui_with_block_info(
        frame: &mut ratatui::Frame,
        content: &str,
        typing_position: usize,
        errors: &[usize],
        stats: &LiveStatistics,
        theme: &Theme,
        current_block: Option<usize>,
        total_blocks: Option<usize>,
    ) {
        let area = frame.area();

        // Create clean, borderless layout with optimal proportions
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),      // Minimal top padding
                Constraint::Length(2),      // Compact title
                Constraint::Percentage(75), // Large code area (hero element) - increased
                Constraint::Length(3),      // Compact stats
                Constraint::Length(1),      // Minimal help
                Constraint::Length(1),      // Bottom padding
            ])
            .split(area);

        // Minimal title area - no borders, subtle text
        // Title with ready state indication
        let title_text = if let (Some(current), Some(total)) = (current_block, total_blocks) {
            if typing_position == 0 && stats.session_duration.as_millis() == 0 {
                format!("Block {}/{} - Ready to type", current, total)
            } else {
                format!("Block {}/{}", current, total)
            }
        } else {
            if typing_position == 0 && stats.session_duration.as_millis() == 0 {
                "CLIKEYRS - Ready to type".to_string()
            } else {
                "CLIKEYRS".to_string()
            }
        };

        let title_style = if typing_position == 0 && stats.session_duration.as_millis() == 0 {
            theme.typography.special.info
        } else {
            theme.typography.special.subtle
        };

        let title = Paragraph::new(title_text)
            .style(title_style)
            .alignment(Alignment::Center);
        frame.render_widget(title, main_chunks[1]);

        // Code display - hero element takes most space
        Self::render_code_block_static(
            frame,
            main_chunks[2],
            content,
            typing_position,
            errors,
            theme,
        );

        // Compact statistics with progress
        let progress = typing_position as f32 / content.chars().count() as f32;
        Self::render_statistics_static(frame, main_chunks[3], stats, theme, progress);

        // Contextual help text based on typing state
        let help_text = if typing_position == 0 && stats.session_duration.as_millis() == 0 {
            "Start typing to begin • ESC: Exit"
        } else {
            "ESC: Exit • Backspace: Correct"
        };

        let help_style = if typing_position == 0 && stats.session_duration.as_millis() == 0 {
            theme.typography.special.info
        } else {
            theme.typography.special.subtle
        };

        let help_widget = Paragraph::new(help_text)
            .style(help_style)
            .alignment(Alignment::Center);
        frame.render_widget(help_widget, main_chunks[4]);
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
        // Find minimum indentation to normalize
        let content_lines: Vec<&str> = content.lines().collect();
        let min_indent = content_lines
            .iter()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                line.chars()
                    .take_while(|&ch| ch == '\t' || ch == ' ')
                    .count()
            })
            .min()
            .unwrap_or(0);

        // Create styled text with normalized indentation and centering
        let mut lines = Vec::new();
        let mut char_index = 0;

        // Calculate dimensions for centering
        let available_width = area.width.saturating_sub(4) as usize;
        let available_height = area.height as usize;

        // Find max display line length after removing common indentation
        let max_display_length = content_lines
            .iter()
            .map(|line| {
                if line.trim().is_empty() {
                    0
                } else {
                    // Convert tabs to 4 spaces for length calculation
                    line.chars()
                        .skip(min_indent)
                        .map(|ch| if ch == '\t' { 4 } else { 1 })
                        .sum::<usize>()
                }
            })
            .max()
            .unwrap_or(0);

        // Calculate horizontal padding for centering
        let horizontal_padding = if available_width > max_display_length {
            (available_width - max_display_length) / 2
        } else {
            1
        };

        for line_text in content_lines {
            let mut line_spans = Vec::new();

            // Add horizontal padding for centering
            for _ in 0..horizontal_padding {
                line_spans.push(Span::styled(" ", Style::default()));
            }

            // Process each character in the line
            for (line_char_index, ch) in line_text.chars().enumerate() {
                let style = if char_index < typing_position {
                    if errors.contains(&char_index) {
                        theme.typography.code.error
                    } else {
                        theme.typography.code.correct
                    }
                } else if char_index == typing_position {
                    theme.typography.code.cursor
                } else {
                    theme.typography.code.pending
                };

                // Skip leading indentation for display, but still count for position
                if line_char_index >= min_indent || line_text.trim().is_empty() {
                    if ch == '\t' {
                        line_spans.push(Span::styled("    ", style));
                    } else {
                        line_spans.push(Span::styled(ch.to_string(), style));
                    }
                }

                char_index += 1;
            }

            lines.push(Line::from(line_spans));

            // Account for newline character (except for last line)
            if char_index < content.chars().count() {
                char_index += 1;
            }
        }

        // Calculate vertical centering
        let content_height = lines.len();
        let vertical_padding = if available_height > content_height {
            (available_height - content_height) / 2
        } else {
            0
        };

        // Add empty lines for vertical centering
        let mut centered_lines = Vec::new();
        for _ in 0..vertical_padding {
            centered_lines.push(Line::from(vec![Span::styled("", Style::default())]));
        }
        centered_lines.extend(lines);

        // Ensure we have content to display
        if centered_lines.is_empty() {
            centered_lines.push(Line::from(vec![Span::styled(
                " ",
                theme.typography.code.cursor,
            )]));
        }

        let text = Text::from(centered_lines);
        let paragraph = Paragraph::new(text)
            .alignment(Alignment::Left)
            .wrap(ratatui::widgets::Wrap { trim: false });

        frame.render_widget(paragraph, area);
    }

    /// Render statistics panel (static version)
    fn render_statistics_static(
        frame: &mut ratatui::Frame,
        area: Rect,
        stats: &LiveStatistics,
        theme: &Theme,
        progress: f32,
    ) {
        // Borderless statistics for clean minimal design
        let inner_area = area;

        // Create horizontal statistics layout for compact display
        let stats_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50), // Left stats
                Constraint::Percentage(50), // Right stats
            ])
            .split(inner_area);

        // Compact left stats: WPM and Accuracy
        let left_stats = format!("WPM: {:.1}  Accuracy: {:.1}%", stats.wpm, stats.accuracy);
        let left_paragraph = Paragraph::new(left_stats)
            .style(theme.components.stats_panel.values)
            .alignment(Alignment::Center);
        frame.render_widget(left_paragraph, stats_chunks[0]);

        // Compact right stats: Characters, Errors, and Progress
        let progress_percent = progress * 100.0;
        let right_stats = format!(
            "Chars: {}  Errors: {}  Progress: {:.1}%",
            stats.chars_typed, stats.errors, progress_percent
        );
        let right_paragraph = Paragraph::new(right_stats)
            .style(theme.components.stats_panel.labels)
            .alignment(Alignment::Center);
        frame.render_widget(right_paragraph, stats_chunks[1]);

        // Remove the performance indicator to save space
    }
}

impl crate::ui::Trainer for ModernTerminalTrainer {
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        // Initialize terminal
        self.initialize_terminal()?;

        // Ensure cleanup happens
        let result = self.run_main_loop(session);
        if let Err(cleanup_err) = self.cleanup_terminal() {
            // Log cleanup error but don't override the main result
            eprintln!("Warning: Terminal cleanup failed: {}", cleanup_err);
        }
        result
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        println!("💬 {}", message);
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        eprintln!("❌ {}", error);
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        if let Some(ref mut terminal) = self.terminal {
            terminal
                .clear()
                .map_err(|e| crate::Error::Training(format!("Failed to clear: {}", e)))?;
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
        println!("✅ {}", message);
        Ok(())
    }

    fn show_warning(&mut self, message: &str) -> Result<()> {
        println!("⚠️ {}", message);
        Ok(())
    }

    fn get_dimensions(&self) -> Result<(u16, u16)> {
        if let Some(ref terminal) = self.terminal {
            let size = terminal
                .size()
                .map_err(|e| crate::Error::Training(format!("Failed to get dimensions: {}", e)))?;
            Ok((size.width, size.height))
        } else {
            crossterm::terminal::size()
                .map_err(|e| crate::Error::Training(format!("Failed to get terminal size: {}", e)))
        }
    }

    fn is_initialized(&self) -> bool {
        self.initialized
    }
}

impl Drop for ModernTerminalTrainer {
    fn drop(&mut self) {
        // Best effort cleanup on drop - ignore errors as we can't handle them
        let _ = self.cleanup_terminal();
    }
}
