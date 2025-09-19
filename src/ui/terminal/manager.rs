//! Terminal manager for basic terminal operations
//!
//! Handles terminal setup, cleanup, and basic operations like clearing,
//! cursor movement, and text output with colors.

use crossterm::{
    cursor,
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{self, Write};

/// Terminal manager for low-level terminal operations
pub struct TerminalManager {
    /// Whether terminal is currently in raw mode
    is_raw_mode: bool,
    /// Whether using alternate screen
    is_alternate_screen: bool,
}

impl TerminalManager {
    /// Create a new terminal manager
    pub fn new() -> Self {
        Self {
            is_raw_mode: false,
            is_alternate_screen: false,
        }
    }

    /// Set up terminal for training (raw mode, alternate screen)
    pub fn setup(&mut self) -> io::Result<()> {
        if !self.is_raw_mode {
            terminal::enable_raw_mode()?;
            self.is_raw_mode = true;
        }

        if !self.is_alternate_screen {
            execute!(
                io::stdout(),
                terminal::EnterAlternateScreen,
                cursor::Hide,
                terminal::Clear(ClearType::All)
            )?;
            self.is_alternate_screen = true;
        }

        Ok(())
    }

    /// Restore terminal to normal state
    pub fn cleanup(&mut self) -> io::Result<()> {
        if self.is_alternate_screen {
            execute!(
                io::stdout(),
                cursor::Show,
                terminal::LeaveAlternateScreen,
                ResetColor
            )?;
            self.is_alternate_screen = false;
        }

        if self.is_raw_mode {
            terminal::disable_raw_mode()?;
            self.is_raw_mode = false;
        }

        Ok(())
    }

    /// Get terminal size
    pub fn size(&self) -> io::Result<(u16, u16)> {
        terminal::size()
    }

    /// Clear the entire terminal screen
    pub fn clear_screen(&self) -> io::Result<()> {
        execute!(io::stdout(), terminal::Clear(ClearType::All))?;
        Ok(())
    }

    /// Move cursor to specific position
    pub fn move_cursor(&self, x: u16, y: u16) -> io::Result<()> {
        execute!(io::stdout(), cursor::MoveTo(x, y))?;
        Ok(())
    }

    /// Print text with specified color
    pub fn print_colored(&self, text: &str, color: Color) -> io::Result<()> {
        execute!(
            io::stdout(),
            SetForegroundColor(color),
            Print(text),
            ResetColor
        )?;
        Ok(())
    }

    /// Print text without color changes
    pub fn print(&self, text: &str) -> io::Result<()> {
        execute!(io::stdout(), Print(text))?;
        Ok(())
    }

    /// Flush output buffer
    pub fn flush(&self) -> io::Result<()> {
        io::stdout().flush()
    }

    /// Check if terminal is set up
    pub fn is_setup(&self) -> bool {
        self.is_raw_mode && self.is_alternate_screen
    }
}

impl Default for TerminalManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TerminalManager {
    fn drop(&mut self) {
        // Ensure terminal is cleaned up even if something goes wrong
        let _ = self.cleanup();
    }
}
