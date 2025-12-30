//! Help popup component.
//!
//! Displays keyboard shortcuts and help information in a centered popup.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

use super::Component;
use crate::action::Action;
use crate::Result;

/// Help popup component.
pub struct HelpPopup {
    /// Whether the popup is visible
    visible: bool,
    /// Help entries: (key, description)
    entries: Vec<(String, String)>,
    /// Scroll offset
    scroll: u16,
}

impl Default for HelpPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl HelpPopup {
    /// Create a new help popup with default entries.
    pub fn new() -> Self {
        Self {
            visible: false,
            entries: Self::default_entries(),
            scroll: 0,
        }
    }

    /// Default keyboard shortcuts.
    fn default_entries() -> Vec<(String, String)> {
        vec![
            ("q / Ctrl+c".into(), "Quit application".into()),
            ("?".into(), "Toggle help".into()),
            ("Esc".into(), "Close popup / Go back".into()),
            ("".into(), "".into()),
            ("--- Navigation ---".into(), "".into()),
            ("j / Down".into(), "Move down".into()),
            ("k / Up".into(), "Move up".into()),
            ("h / Left".into(), "Move left".into()),
            ("l / Right".into(), "Move right".into()),
            ("g / Home".into(), "Go to first item".into()),
            ("G / End".into(), "Go to last item".into()),
            ("Ctrl+u / PgUp".into(), "Page up".into()),
            ("Ctrl+d / PgDn".into(), "Page down".into()),
            ("".into(), "".into()),
            ("--- Tabs ---".into(), "".into()),
            ("Tab".into(), "Next tab".into()),
            ("Shift+Tab".into(), "Previous tab".into()),
            ("".into(), "".into()),
            ("--- Actions ---".into(), "".into()),
            ("Enter / Space".into(), "Select / Confirm".into()),
            ("Ctrl+z".into(), "Suspend TUI".into()),
        ]
    }

    /// Show the popup.
    pub fn show(&mut self) {
        self.visible = true;
        self.scroll = 0;
    }

    /// Hide the popup.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggle visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        if self.visible {
            self.scroll = 0;
        }
    }

    /// Check if visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Add custom help entries.
    pub fn add_entries(&mut self, entries: Vec<(String, String)>) {
        self.entries.extend(entries);
    }

    /// Set all entries (replaces defaults).
    pub fn set_entries(&mut self, entries: Vec<(String, String)>) {
        self.entries = entries;
    }

    /// Calculate centered rect for popup.
    fn centered_rect(&self, percent_x: u16, percent_y: u16, area: Rect) -> Rect {
        let popup_layout = Layout::vertical([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

        Layout::horizontal([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
    }
}

impl Component for HelpPopup {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        if !self.visible {
            return Ok(None);
        }

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => {
                self.hide();
                Ok(None)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll = self.scroll.saturating_add(1);
                Ok(None)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll = self.scroll.saturating_sub(1);
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        let popup_area = self.centered_rect(60, 70, area);

        // Clear the area behind the popup
        frame.render_widget(Clear, popup_area);

        // Build help text
        let mut lines: Vec<Line> = Vec::new();

        for (key, desc) in &self.entries {
            if key.is_empty() && desc.is_empty() {
                lines.push(Line::from(""));
            } else if key.starts_with("---") {
                lines.push(Line::from(Span::styled(
                    key.clone(),
                    Style::default().fg(Color::Yellow).bold(),
                )));
            } else {
                let key_span = Span::styled(
                    format!("{:18}", key),
                    Style::default().fg(Color::Cyan).bold(),
                );
                let desc_span = Span::styled(desc.clone(), Style::default().fg(Color::White));
                lines.push(Line::from(vec![key_span, desc_span]));
            }
        }

        let text = Text::from(lines);

        let help_block = Block::default()
            .title(" Help ")
            .title_style(Style::default().fg(Color::Yellow).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .style(Style::default().bg(Color::Black));

        let paragraph = Paragraph::new(text)
            .block(help_block)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0));

        frame.render_widget(paragraph, popup_area);
    }
}
