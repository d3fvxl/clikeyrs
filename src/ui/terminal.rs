//! Terminal-based user interface implementation

use crate::config::UiConfig;
use crate::dictionary::types::{SessionSummary, TrainingSession};
use crate::ui::Trainer;
use crate::Result;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

/// Terminal-based trainer implementation
pub struct TerminalTrainer {
    config: UiConfig,
}

impl TerminalTrainer {
    /// Create a new terminal trainer
    pub fn new(config: UiConfig) -> Self {
        Self { config }
    }

    /// Set up terminal for training (raw mode, alternate screen)
    fn setup_terminal(&self) -> io::Result<()> {
        terminal::enable_raw_mode()?;
        execute!(
            io::stdout(),
            terminal::EnterAlternateScreen,
            cursor::Hide,
            terminal::Clear(ClearType::All)
        )?;
        Ok(())
    }

    /// Restore terminal to normal state
    fn cleanup_terminal(&self) -> io::Result<()> {
        execute!(
            io::stdout(),
            cursor::Show,
            terminal::LeaveAlternateScreen,
            ResetColor
        )?;
        terminal::disable_raw_mode()?;
        Ok(())
    }

    /// Get terminal size
    fn get_terminal_size(&self) -> io::Result<(u16, u16)> {
        terminal::size()
    }

    /// Clear the terminal screen
    fn clear_screen(&self) -> io::Result<()> {
        execute!(io::stdout(), terminal::Clear(ClearType::All))?;
        Ok(())
    }

    /// Move cursor to position
    fn move_cursor(&self, x: u16, y: u16) -> io::Result<()> {
        execute!(io::stdout(), cursor::MoveTo(x, y))?;
        Ok(())
    }

    /// Print text with color
    fn print_colored(&self, text: &str, color: Color) -> io::Result<()> {
        execute!(
            io::stdout(),
            SetForegroundColor(color),
            Print(text),
            ResetColor
        )?;
        Ok(())
    }

    /// Handle keyboard input during typing
    fn handle_input(&self) -> io::Result<Option<char>> {
        // Poll for input events
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(KeyEvent {
                    code: KeyCode::Char(c),
                    modifiers: KeyModifiers::NONE,
                    ..
                }) => Ok(Some(c)),
                Event::Key(KeyEvent {
                    code: KeyCode::Char(c),
                    modifiers: KeyModifiers::SHIFT,
                    ..
                }) => Ok(Some(c)), // Handle capital letters with Shift
                Event::Key(KeyEvent {
                    code: KeyCode::Char('c'),
                    modifiers: KeyModifiers::CONTROL,
                    ..
                }) => {
                    // Ctrl+C - signal to exit immediately
                    Err(io::Error::new(io::ErrorKind::Interrupted, "User interrupted"))
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Esc, ..
                }) => {
                    // Escape - signal to exit gracefully
                    Err(io::Error::new(io::ErrorKind::Interrupted, "User interrupted"))
                }
                _ => Ok(Some('\0')), // Ignore other events
            }
        } else {
            Ok(Some('\0')) // No input available
        }
    }

    /// Display the current block content with typing progress
    fn display_block(&self, block_text: &str, typed_chars: usize, errors: &[bool]) -> io::Result<()> {
        let (width, height) = self.get_terminal_size()?;

        self.clear_screen()?;

        // Display title
        let title = "🎯 Keyboard Trainer";
        let title_x = (width.saturating_sub(title.len() as u16)) / 2;
        self.move_cursor(title_x, 2)?;
        let title_color = if self.config.use_colors { Color::Cyan } else { Color::White };
        self.print_colored(title, title_color)?;

        // Display block content with colors
        let lines: Vec<&str> = block_text.lines().collect();
        let available_height = height.saturating_sub(8); // Leave space for title and stats
        let content_height = lines.len() as u16;

        // Center the content block vertically
        let start_y = if content_height < available_height {
            4 + (available_height - content_height) / 2
        } else {
            4 // Minimum offset from title
        };

        let mut char_index = 0;
        for (line_num, line) in lines.iter().enumerate() {
            let y = start_y + line_num as u16;
            if y >= height - 4 { break; } // Leave space for stats

            // Handle line wrapping for very long lines
            let max_line_width = width.saturating_sub(4) as usize;
            let line_chars: Vec<char> = line.chars().collect();

            if line_chars.len() <= max_line_width {
                // Center normal-length lines
                let line_width = line_chars.len() as u16;
                let line_x = (width.saturating_sub(line_width)) / 2;
                self.move_cursor(line_x, y)?;

                for ch in line_chars {
                    let color = if !self.config.use_colors {
                        Color::White
                    } else if char_index < typed_chars {
                        if char_index < errors.len() && errors[char_index] {
                            Color::Red // Error
                        } else {
                            Color::Green // Correct
                        }
                    } else if char_index == typed_chars {
                        Color::Yellow // Current position
                    } else {
                        Color::DarkGrey // Not yet typed
                    };

                    self.print_colored(&ch.to_string(), color)?;
                    char_index += 1;
                }
            } else {
                // For very long lines, left-align with small margin
                self.move_cursor(2, y)?;

                for (pos, ch) in line_chars.iter().enumerate() {
                    if pos >= max_line_width {
                        break; // Truncate very long lines
                    }

                    let color = if !self.config.use_colors {
                        Color::White
                    } else if char_index < typed_chars {
                        if char_index < errors.len() && errors[char_index] {
                            Color::Red // Error
                        } else {
                            Color::Green // Correct
                        }
                    } else if char_index == typed_chars {
                        Color::Yellow // Current position
                    } else {
                        Color::DarkGrey // Not yet typed
                    };

                    self.print_colored(&ch.to_string(), color)?;
                    char_index += 1;
                }
            }

            // Handle newline character
            if line_num < lines.len() - 1 {
                char_index += 1; // Account for newline
            }
        }

        io::stdout().flush()?;
        Ok(())
    }

    /// Display statistics at the bottom
    fn display_stats(&self, start_time: Instant, typed_chars: usize, errors: &[bool]) -> io::Result<()> {
        let (width, height) = self.get_terminal_size()?;
        let stats_y = height - 2;

        let elapsed = start_time.elapsed();
        let minutes = elapsed.as_secs() / 60;
        let seconds = elapsed.as_secs() % 60;

        let error_count = errors.iter().filter(|&&e| e).count();
        let accuracy = if typed_chars > 0 {
            ((typed_chars - error_count) as f64 / typed_chars as f64 * 100.0) as u32
        } else {
            100
        };

        let wpm = if elapsed.as_secs() > 0 {
            (typed_chars as f64 / 5.0) / (elapsed.as_secs() as f64 / 60.0)
        } else {
            0.0
        };

        let stats_text = format!(
            "Time: {:02}:{:02} | Chars: {} | Errors: {} | Accuracy: {}% | WPM: {:.0}",
            minutes, seconds, typed_chars, error_count, accuracy, wpm
        );

        let stats_x = (width.saturating_sub(stats_text.len() as u16)) / 2;
        self.move_cursor(stats_x, stats_y)?;
        let stats_color = if self.config.use_colors { Color::Cyan } else { Color::White };
        self.print_colored(&stats_text, stats_color)?;

        Ok(())
    }

    /// Run typing practice for a single block
    fn practice_block(&self, block_text: &str) -> Result<(usize, Vec<bool>, Duration)> {
        let start_time = Instant::now();
        let mut typed_chars = 0;
        let mut errors = Vec::new();
        let block_chars: Vec<char> = block_text.chars().collect();

        loop {
            // Display current state
            self.display_block(block_text, typed_chars, &errors)?;
            self.display_stats(start_time, typed_chars, &errors)?;

            // Check if we've completed the block
            if typed_chars >= block_chars.len() {
                break;
            }

            // Handle input - this will return an error on Ctrl+C
            match self.handle_input() {
                Ok(Some('\0')) => continue, // No input or ignored input
                Ok(Some(input_char)) => {
                    let expected_char = block_chars[typed_chars];
                    let is_error = input_char != expected_char;

                    errors.push(is_error);
                    typed_chars += 1;

                    // Add a small delay to make the typing feel more natural
                    std::thread::sleep(Duration::from_millis(10));
                }
                Ok(None) => {
                    // This shouldn't happen with our current implementation
                    return Ok((typed_chars, errors, start_time.elapsed()));
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                    // User pressed Ctrl+C or Esc - exit immediately
                    return Ok((typed_chars, errors, start_time.elapsed()));
                }
                Err(e) => {
                    return Err(crate::Error::Training(format!("Input error: {}", e)));
                }
            }
        }

        Ok((typed_chars, errors, start_time.elapsed()))
    }

    /// Show completion message
    fn show_completion(&self, typed_chars: usize, errors: &[bool], duration: Duration) -> io::Result<()> {
        let (width, height) = self.get_terminal_size()?;
        self.clear_screen()?;

        let error_count = errors.iter().filter(|&&e| e).count();
        let accuracy = if typed_chars > 0 {
            (typed_chars - error_count) as f64 / typed_chars as f64 * 100.0
        } else {
            100.0
        };

        let wpm = if duration.as_secs() > 0 {
            (typed_chars as f64 / 5.0) / (duration.as_secs() as f64 / 60.0)
        } else {
            0.0
        };

        let results = vec![
            "🎉 Block Completed!".to_string(),
            "".to_string(),
            format!("Characters typed: {}", typed_chars),
            format!("Errors: {}", error_count),
            format!("Accuracy: {:.1}%", accuracy),
            format!("WPM: {:.1}", wpm),
            format!("Time: {:.1}s", duration.as_secs_f64()),
            "".to_string(),
            "Press any key to continue...".to_string(),
        ];

        let start_y = (height - results.len() as u16) / 2;

        for (i, line) in results.iter().enumerate() {
            let x = (width.saturating_sub(line.len() as u16)) / 2;
            self.move_cursor(x, start_y + i as u16)?;

            let color = if i == 0 {
                Color::Green
            } else if line.contains("Accuracy") || line.contains("WPM") {
                Color::Cyan
            } else {
                Color::White
            };

            self.print_colored(line, color)?;
        }

        io::stdout().flush()?;

        // Wait for any key, but allow Ctrl+C to exit
        loop {
            if event::poll(Duration::from_millis(100))? {
                match event::read()? {
                    Event::Key(KeyEvent {
                        code: KeyCode::Char('c'),
                        modifiers: KeyModifiers::CONTROL,
                        ..
                    }) => {
                        // Exit immediately on Ctrl+C
                        return Ok(());
                    }
                    Event::Key(KeyEvent {
                        code: KeyCode::Esc, ..
                    }) => {
                        // Exit immediately on Escape
                        return Ok(());
                    }
                    Event::Key(_) => {
                        break;
                    }
                    _ => continue,
                }
            }
        }

        Ok(())
    }
}

impl Trainer for TerminalTrainer {
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary> {
        // Setup terminal
        if let Err(e) = self.setup_terminal() {
            return Err(crate::Error::Training(format!("Failed to setup terminal: {}", e)));
        }

        // Ensure cleanup happens even if something goes wrong
        let result = (|| -> Result<SessionSummary> {
            session.start().map_err(|e| crate::Error::Training(format!("Failed to start session: {}", e)))?;

            while session.should_continue() {
                if let Ok(Some(block)) = session.next_block() {
                    let block_text = block.text_content();

                    // Practice this block
                    match self.practice_block(&block_text) {
                        Ok((typed_chars, errors, duration)) => {
                            // Check if user completed any characters (if not, they likely interrupted)
                            if typed_chars == 0 && errors.is_empty() {
                                // User interrupted immediately, exit gracefully
                                let summary = session.stop();
                                return Ok(summary);
                            }

                            // Calculate statistics for this block
                            let error_count = errors.iter().filter(|&&e| e).count();

                            // Create statistics
                            let stats = crate::core::Statistics::new(
                                typed_chars,
                                error_count,
                                duration,
                                typed_chars, // raw keystrokes (simplified for now)
                            );

                            session.record_block_result(stats).map_err(|e| crate::Error::Training(format!("Failed to record result: {}", e)))?;

                            // Show completion, but handle user interruption during display
                            if let Err(_) = self.show_completion(typed_chars, &errors, duration) {
                                // If display fails due to interruption, just stop the session
                                let summary = session.stop();
                                return Ok(summary);
                            }
                        }
                        Err(e) => {
                            // Check if this was an interruption vs a real error
                            if e.to_string().contains("interrupted") {
                                let summary = session.stop();
                                return Ok(summary);
                            }
                            return Err(crate::Error::Training(format!("Practice error: {}", e)));
                        }
                    }
                } else {
                    break;
                }
            }

            let summary = session.complete();
            Ok(summary)
        })();

        // Always cleanup terminal
        let _ = self.cleanup_terminal();

        // Return result or error
        result
    }

    fn show_message(&mut self, message: &str) -> Result<()> {
        println!("ℹ️  {}", message);
        Ok(())
    }

    fn show_error(&mut self, error: &str) -> Result<()> {
        eprintln!("❌ {}", error);
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        if let Err(e) = self.clear_screen() {
            return Err(crate::Error::Training(format!("Failed to clear screen: {}", e)));
        }
        Ok(())
    }
}

impl Drop for TerminalTrainer {
    fn drop(&mut self) {
        // Ensure terminal is cleaned up even if something goes wrong
        let _ = self.cleanup_terminal();
    }
}
