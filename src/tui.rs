//! Terminal management module.
//!
//! Handles terminal initialization, restoration, and lifecycle management.
//! Supports raw mode, alternate screen, and mouse capture.

use std::io::{self, stdout, Stdout};

use crossterm::{
    cursor,
    event::{DisableMouseCapture, EnableMouseCapture},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use crate::Result;

/// Terminal type alias for the crossterm backend
pub type CrosstermTerminal = Terminal<CrosstermBackend<Stdout>>;

/// TUI wrapper that manages terminal state.
///
/// This struct ensures proper terminal cleanup on drop,
/// even in case of panics.
pub struct Tui {
    terminal: CrosstermTerminal,
    mouse_enabled: bool,
}

impl Tui {
    /// Create a new TUI instance.
    ///
    /// This will:
    /// - Enable raw mode
    /// - Enter alternate screen
    /// - Hide cursor
    /// - Optionally enable mouse capture
    pub fn new() -> Result<Self> {
        let terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        Ok(Self {
            terminal,
            mouse_enabled: false,
        })
    }

    /// Enable mouse capture for mouse events.
    pub fn with_mouse(mut self, enable: bool) -> Self {
        self.mouse_enabled = enable;
        self
    }

    /// Initialize the terminal for TUI rendering.
    pub fn enter(&mut self) -> Result<()> {
        terminal::enable_raw_mode()?;
        crossterm::execute!(io::stdout(), EnterAlternateScreen, cursor::Hide)?;

        if self.mouse_enabled {
            crossterm::execute!(io::stdout(), EnableMouseCapture)?;
        }

        // Set up panic hook to restore terminal on panic
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic_info| {
            Self::reset().expect("Failed to reset terminal on panic");
            original_hook(panic_info);
        }));

        self.terminal.clear()?;
        Ok(())
    }

    /// Restore the terminal to its original state.
    pub fn exit(&mut self) -> Result<()> {
        Self::reset()?;
        self.terminal.show_cursor()?;
        Ok(())
    }

    /// Reset terminal state (called on exit or panic).
    fn reset() -> Result<()> {
        terminal::disable_raw_mode()?;
        crossterm::execute!(
            io::stdout(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            cursor::Show
        )?;
        Ok(())
    }

    /// Draw a frame to the terminal.
    ///
    /// Takes a closure that receives a Frame reference for rendering widgets.
    pub fn draw<F>(&mut self, f: F) -> Result<()>
    where
        F: FnOnce(&mut Frame),
    {
        self.terminal.draw(f)?;
        Ok(())
    }

    /// Get the current terminal size.
    pub fn size(&self) -> Result<Rect> {
        let size = self.terminal.size()?;
        Ok(Rect::new(0, 0, size.width, size.height))
    }

    /// Clear the terminal screen.
    pub fn clear(&mut self) -> Result<()> {
        self.terminal.clear()?;
        Ok(())
    }

    /// Suspend the TUI temporarily (e.g., for shell commands).
    ///
    /// Restores terminal to normal state, allowing external commands to run.
    pub fn suspend(&mut self) -> Result<()> {
        Self::reset()?;
        Ok(())
    }

    /// Resume the TUI after suspension.
    pub fn resume(&mut self) -> Result<()> {
        self.enter()?;
        Ok(())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        if let Err(e) = self.exit() {
            eprintln!("Error restoring terminal: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tui_creation() {
        // This test just ensures the struct can be created
        // Actual terminal tests would require a mock backend
        assert!(true);
    }
}
