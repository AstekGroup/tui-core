//! Status bar component.
//!
//! Displays application status, mode, and key hints at the bottom of the screen.

use chrono::Local;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

use super::Component;
use crate::Result;

/// Application mode displayed in the status bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppMode {
    #[default]
    Normal,
    Insert,
    Command,
    Help,
    Custom(String),
}

impl std::fmt::Display for AppMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppMode::Normal => write!(f, "NORMAL"),
            AppMode::Insert => write!(f, "INSERT"),
            AppMode::Command => write!(f, "COMMAND"),
            AppMode::Help => write!(f, "HELP"),
            AppMode::Custom(s) => write!(f, "{}", s.to_uppercase()),
        }
    }
}

/// Status bar component.
pub struct StatusBar {
    /// Current application mode
    mode: AppMode,
    /// Status message (left side)
    message: String,
    /// Show clock
    show_clock: bool,
    /// Custom right-side content
    right_content: Option<String>,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusBar {
    /// Create a new status bar.
    pub fn new() -> Self {
        Self {
            mode: AppMode::Normal,
            message: String::new(),
            show_clock: true,
            right_content: None,
        }
    }

    /// Set the current mode.
    pub fn set_mode(&mut self, mode: AppMode) {
        self.mode = mode;
    }

    /// Get the current mode.
    pub fn mode(&self) -> &AppMode {
        &self.mode
    }

    /// Set the status message.
    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    /// Clear the status message.
    pub fn clear_message(&mut self) {
        self.message.clear();
    }

    /// Toggle clock display.
    pub fn set_show_clock(&mut self, show: bool) {
        self.show_clock = show;
    }

    /// Set custom right-side content.
    pub fn set_right_content(&mut self, content: Option<String>) {
        self.right_content = content;
    }

    /// Get mode style based on current mode.
    fn mode_style(&self) -> Style {
        match self.mode {
            AppMode::Normal => Style::default().bg(Color::Blue).fg(Color::White).bold(),
            AppMode::Insert => Style::default().bg(Color::Green).fg(Color::Black).bold(),
            AppMode::Command => Style::default().bg(Color::Yellow).fg(Color::Black).bold(),
            AppMode::Help => Style::default().bg(Color::Magenta).fg(Color::White).bold(),
            AppMode::Custom(_) => Style::default().bg(Color::Cyan).fg(Color::Black).bold(),
        }
    }
}

impl Component for StatusBar {
    fn render(&self, frame: &mut Frame, area: Rect) {
        // Build the status line
        let mode_text = format!(" {} ", self.mode);
        let mode_span = Span::styled(mode_text, self.mode_style());

        let message_span = Span::styled(
            format!(" {} ", self.message),
            Style::default().fg(Color::White),
        );

        // Right side: clock or custom content
        let right_text = if let Some(ref content) = self.right_content {
            content.clone()
        } else if self.show_clock {
            Local::now().format(" %H:%M:%S ").to_string()
        } else {
            String::new()
        };

        let right_span = Span::styled(right_text.clone(), Style::default().fg(Color::DarkGray));

        // Calculate padding for right alignment
        let left_len = self.mode.to_string().len() + 3 + self.message.len() + 2;
        let right_len = right_text.len();
        let padding = area
            .width
            .saturating_sub(left_len as u16 + right_len as u16);

        let line = Line::from(vec![
            mode_span,
            message_span,
            Span::raw(" ".repeat(padding as usize)),
            right_span,
        ]);

        let paragraph = Paragraph::new(line)
            .style(Style::default().bg(Color::DarkGray).fg(Color::White));

        frame.render_widget(paragraph, area);
    }

    fn on_tick(&mut self) -> Result<Option<crate::Action>> {
        // Clock updates on tick
        Ok(None)
    }
}
