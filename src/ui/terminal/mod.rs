//! Modern terminal trainer implementation using ratatui
//!
//! This module provides a complete rewrite of the terminal UI using modern
//! patterns, ratatui for rendering, and a comprehensive widget system.

use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::theme::Theme;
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
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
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
    Completed {
        stats: crate::core::Statistics,
    },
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
        let session_start_time = Instant::now();

        // Start the session first
        session.start()
            .map_err(|e| crate::Error::Training(format!("Failed to start session: {}", e)))?;

        // Main session loop - continue until all blocks are completed or user exits
        loop {
            // Get the current training block
            let content = if let Some(block) = session.current_block() {
                block.text_content()
            } else {
                // No more blocks - session is complete
                break;
            };

            // Run the current block
            let block_result = self.run_block_loop(&content, session_start_time)?;

            match block_result {
                BlockResult::Completed { stats, .. } => {
                    // Record the block result
                    session.record_block_result(stats)
                        .map_err(|e| crate::Error::Training(format!("Failed to record result: {}", e)))?;

                    // Show completion message and brief pause
                    self.show_block_completion_message()?;

                    // Try to move to the next block
                    if session.next_block().map_err(|e| crate::Error::Training(format!("Failed to get next block: {}", e)))?.is_none() {
                        // No more blocks - session complete
                        break;
                    }
                    // Continue with next block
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
    fn run_block_loop(&mut self, content: &str, session_start_time: Instant) -> Result<BlockResult> {
        let block_start_time = Instant::now();
        let mut typing_position = 0;
        let mut errors = Vec::new();
        let content_chars: Vec<char> = content.chars().collect();

        loop {
            // Handle events
            if let Ok(true) = event::poll(Duration::from_millis(16)) {
                if let Ok(event) = event::read() {
                    match event {
                        Event::Key(KeyEvent { code: KeyCode::Esc, .. }) |
                        Event::Key(KeyEvent { code: KeyCode::Char('c'), modifiers: event::KeyModifiers::CONTROL, .. }) => {
                            return Ok(BlockResult::UserExit);
                        }
                        Event::Key(KeyEvent { code: KeyCode::Char(ch), .. }) => {
                            if typing_position < content_chars.len() {
                                let expected_char = content_chars[typing_position];
                                let is_correct = ch == expected_char;

                                if !is_correct {
                                    errors.push(typing_position);
                                }

                                typing_position += 1;
                                self.update_statistics(typing_position, &errors, session_start_time.elapsed());
                            }
                        }
                        Event::Key(KeyEvent { code: KeyCode::Backspace, .. }) => {
                            if typing_position > 0 {
                                typing_position -= 1;
                                // Remove error if it was at this position
                                if let Some(pos) = errors.iter().position(|&x| x == typing_position) {
                                    errors.remove(pos);
                                }
                                self.update_statistics(typing_position, &errors, session_start_time.elapsed());
                            }
                        }
                        _ => {}
                    }
                }
            }

            // Check if block is completed
            if typing_position >= content_chars.len() {
                // Block completed - create statistics and return
                let final_stats = crate::core::Statistics::new(
                    typing_position,
                    errors.len(),
                    block_start_time.elapsed(),
                    content_chars.len(),
                );

                return Ok(BlockResult::Completed {
                    stats: final_stats,
                });
            }

            // Render the UI
            if let Some(ref mut terminal) = self.terminal {
                let theme = self.theme.clone();
                let stats = self.stats.clone();
                terminal.draw(|frame| {
                    Self::render_training_ui_static(
                        frame,
                        content,
                        typing_position,
                        &errors,
                        &stats,
                        &theme,
                    );
                }).map_err(|e| crate::Error::Training(format!("Failed to render: {}", e)))?;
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
        Self::render_training_ui_with_block_info(
            frame, content, typing_position, errors, stats, theme, None, None
        )
    }

    /// Render the training UI with block information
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
        let area = frame.size();

        // Create horizontal padding for entire app
        let horizontal_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(2),      // Left padding
                Constraint::Min(40),        // Main content area
                Constraint::Length(2),      // Right padding
            ])
            .split(area);

        // Create main layout with proper vertical spacing
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),      // Top padding
                Constraint::Min(15),        // Main content area
                Constraint::Length(1),      // Bottom padding
            ])
            .split(horizontal_chunks[1]);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),      // Title
                Constraint::Length(3),      // Spacer after title - increased for better breathing room
                Constraint::Min(10),        // Code area - increased minimum height
                Constraint::Length(3),      // Spacer before progress - increased
                Constraint::Length(1),      // Progress
                Constraint::Length(4),      // Stats
                Constraint::Length(2),      // Help
            ])
            .split(main_chunks[1]);

        // Title with block information and enhanced styling
        let title_text = if let (Some(current), Some(total)) = (current_block, total_blocks) {
            format!("⌨️  CLIKEYRS - Modern Keyboard Trainer - Block {}/{}", current, total)
        } else {
            "⌨️  CLIKEYRS - Modern Keyboard Trainer".to_string()
        };

        let title = Paragraph::new(title_text)
            .style(theme.typography.headings.title)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.components.borders.focused)
                    .title(" Training Session ")
            );
        frame.render_widget(title, chunks[0]);

        // Code display - centered between spacers (chunks[2])
        Self::render_code_block_static(frame, chunks[2], content, typing_position, errors, theme);

        // Progress bar - now at chunks[4] with enhanced visual design
        let progress = typing_position as f32 / content.chars().count() as f32;
        let progress_percent = progress * 100.0;

        // Create a visual progress bar with blocks
        let bar_width = chunks[4].width.saturating_sub(20) as usize; // Leave space for text
        let filled_blocks = ((progress * bar_width as f32) as usize).min(bar_width);
        let empty_blocks = bar_width - filled_blocks;

        let progress_bar = "█".repeat(filled_blocks) + &"░".repeat(empty_blocks);
        let progress_text = format!("📊 Progress: {:.1}% [{}]", progress_percent, progress_bar);

        let progress_widget = Paragraph::new(progress_text)
            .style(if progress_percent >= 75.0 {
                theme.components.stats_panel.good_values
            } else if progress_percent >= 25.0 {
                theme.typography.special.info
            } else {
                theme.typography.special.warning
            })
            .alignment(Alignment::Center);
        frame.render_widget(progress_widget, chunks[4]);

        // Statistics - now at chunks[5]
        Self::render_statistics_static(frame, chunks[5], stats, theme);

        // Help with block completion info - now at chunks[6] with enhanced styling
        let help_text = if current_block.is_some() && total_blocks.is_some() {
            "💡 ESC: Exit | Backspace: Correct Mistakes | Complete this block to continue"
        } else {
            "💡 ESC: Exit | Backspace: Correct Mistakes | Focus and accuracy over speed"
        };
        let help_widget = Paragraph::new(help_text)
            .style(theme.typography.special.info)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(theme.components.borders.default)
            );
        frame.render_widget(help_widget, chunks[6]);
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

        // Create styled text with proper centering
        // Create main layout with proper vertical spacing for centering
        let content_lines: Vec<&str> = content.lines().collect();
        let mut lines = Vec::new();
        let mut char_index = 0;

        // Calculate available dimensions with additional padding
        let available_width = inner_area.width.saturating_sub(8) as usize; // More horizontal margin
        let available_height = inner_area.height as usize;

        // Find the maximum line length for horizontal centering
        let max_line_length = content_lines.iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0);

        // Process each line with proper character index tracking
        for (line_idx, line_text) in content_lines.iter().enumerate() {
            let mut current_line = Vec::new();
            let line_chars: Vec<char> = line_text.chars().collect();

            // Calculate horizontal padding for centering
            let line_length = line_chars.len();
            let horizontal_padding = if available_width > max_line_length && available_width > line_length {
                (available_width - max_line_length) / 2
            } else {
                2 // Minimum padding
            };

            // Add leading padding spaces for centering
            for _ in 0..horizontal_padding {
                current_line.push(Span::styled(" ", Style::default()));
            }

            // Process each character in the line
            for &ch in &line_chars {
                let style = if char_index < typing_position {
                    // Already typed
                    if errors.contains(&char_index) {
                        theme.typography.code.error
                    } else {
                        theme.typography.code.correct
                    }
                } else if char_index == typing_position {
                    // Current position - make it very visible with enhanced styling
                    theme.typography.code.cursor
                        .add_modifier(ratatui::style::Modifier::BOLD)
                        .add_modifier(ratatui::style::Modifier::REVERSED)
                        .add_modifier(ratatui::style::Modifier::UNDERLINED)
                } else {
                    // Not yet typed
                    theme.typography.code.pending
                };

                current_line.push(Span::styled(ch.to_string(), style));
                char_index += 1;
            }

            lines.push(Line::from(current_line));

            // Account for newline character except for the last line
            if line_idx < content_lines.len() - 1 {
                char_index += 1;
            }
        }

        // Calculate vertical centering - center within the allocated code area
        let content_height = lines.len();
        let vertical_padding = if available_height > content_height + 6 {
            // Center vertically within the code area with more generous spacing
            (available_height - content_height) / 2
        } else if available_height > content_height + 2 {
            3 // Increased minimum top padding for better appearance
        } else {
            1 // Very minimal padding if space is tight
        };

        // Add empty lines at the top for vertical centering
        let mut centered_lines = Vec::new();
        for _ in 0..vertical_padding {
            centered_lines.push(Line::from(vec![Span::styled("", Style::default())]));
        }
        centered_lines.extend(lines);

        let paragraph = Paragraph::new(Text::from(centered_lines))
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

        // Create statistics layout with more space
        let stats_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),      // Top spacing
                Constraint::Length(1),      // Performance stats
                Constraint::Length(1),      // Progress stats
                Constraint::Length(1),      // Bottom spacing
            ])
            .split(inner_area);

        // Line 1: WPM and Accuracy with performance-based styling
        let accuracy_style = if stats.accuracy >= 95.0 {
            theme.components.stats_panel.good_values
        } else if stats.accuracy >= 85.0 {
            theme.components.stats_panel.values
        } else {
            theme.components.stats_panel.poor_values
        };

        let wpm_style = if stats.wpm >= 40.0 {
            theme.components.stats_panel.good_values
        } else if stats.wpm >= 25.0 {
            theme.components.stats_panel.values
        } else {
            theme.components.stats_panel.poor_values
        };

        let line1 = format!(
            "WPM: {:.1} | Net WPM: {:.1} | Accuracy: {:.1}%",
            stats.wpm, stats.net_wpm, stats.accuracy
        );
        let wpm_paragraph = Paragraph::new(line1)
            .style(wpm_style)
            .alignment(Alignment::Center);
        frame.render_widget(wpm_paragraph, stats_chunks[1]);

        // Line 2: Characters and Errors with better formatting
        let line2 = format!(
            "Characters: {} | Errors: {} | Time: {:.1}s",
            stats.chars_typed,
            stats.errors,
            stats.session_duration.as_secs_f64()
        );
        let chars_paragraph = Paragraph::new(line2)
            .style(theme.components.stats_panel.labels)
            .alignment(Alignment::Center);
        frame.render_widget(chars_paragraph, stats_chunks[2]);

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

            // Wait for user input with timeout to prevent hanging
            let timeout = Duration::from_secs(30); // 30 second timeout
            let start = std::time::Instant::now();
            loop {
                if event::poll(Duration::from_millis(100))? {
                    if let Ok(Event::Key(_)) = event::read() {
                        break;
                    }
                }
                if start.elapsed() > timeout {
                    break; // Prevent infinite hang
                }
            }
        }

        self.cleanup_terminal()?;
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

            // Wait for user input with timeout
            let timeout = Duration::from_secs(30);
            let start = std::time::Instant::now();
            loop {
                if event::poll(Duration::from_millis(100))? {
                    if let Ok(Event::Key(_)) = event::read() {
                        break;
                    }
                }
                if start.elapsed() > timeout {
                    break;
                }
            }
        }

        self.cleanup_terminal()?;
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

            let timeout = Duration::from_secs(30);
            let start = std::time::Instant::now();
            loop {
                if event::poll(Duration::from_millis(100))? {
                    if let Ok(Event::Key(_)) = event::read() {
                        break;
                    }
                }
                if start.elapsed() > timeout {
                    break;
                }
            }
        }

        self.cleanup_terminal()?;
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

            let timeout = Duration::from_secs(30);
            let start = std::time::Instant::now();
            loop {
                if event::poll(Duration::from_millis(100))? {
                    if let Ok(Event::Key(_)) = event::read() {
                        break;
                    }
                }
                if start.elapsed() > timeout {
                    break;
                }
            }
        }

        self.cleanup_terminal()?;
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

impl ModernTerminalTrainer {
    /// Show block completion message with brief pause
    fn show_block_completion_message(&mut self) -> Result<()> {
        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(|frame| {
                let area = frame.size();
                let popup_area = crate::ui::widgets::centered_rect(50, 20, area);

                frame.render_widget(Clear, popup_area);

                let block = Block::default()
                    .title("Block Complete!")
                    .borders(Borders::ALL)
                    .border_style(self.theme.components.borders.success);

                let paragraph = Paragraph::new("✅ Great job! Moving to next block...")
                    .style(self.theme.typography.special.success)
                    .alignment(Alignment::Center)
                    .block(block);

                frame.render_widget(paragraph, popup_area);
            }).map_err(|e| crate::Error::Training(format!("Failed to render completion message: {}", e)))?;

            // Brief pause to show the completion message
            std::thread::sleep(Duration::from_millis(1500));
        }
        Ok(())
    }
}

impl Drop for ModernTerminalTrainer {
    fn drop(&mut self) {
        // Best effort cleanup on drop - ignore errors as we can't handle them
        let _ = self.cleanup_terminal();
    }
}
