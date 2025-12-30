//! Info panel component showing fractal information

use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::fractals::Viewport;

/// Info panel component
pub struct InfoPanel {
    /// Current viewport info
    pub viewport: Viewport,
    /// Current fractal description
    pub description: String,
    /// Render time in ms
    pub render_time_ms: u128,
}

impl Default for InfoPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl InfoPanel {
    /// Create a new info panel
    pub fn new() -> Self {
        Self {
            viewport: Viewport::default(),
            description: String::new(),
            render_time_ms: 0,
        }
    }

    /// Update viewport info
    pub fn update(&mut self, viewport: Viewport, description: String) {
        self.viewport = viewport;
        self.description = description;
    }

    /// Set render time
    pub fn set_render_time(&mut self, time_ms: u128) {
        self.render_time_ms = time_ms;
    }

    /// Render the info panel
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title(" Info ")
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray));

        let lines = vec![
            Line::from(vec![
                Span::styled("Formula: ", Style::default().fg(Color::DarkGray)),
                Span::styled(&self.description, Style::default().fg(Color::Yellow)),
            ]),
            Line::from(vec![
                Span::styled("Center:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("({:.6}, {:.6})", self.viewport.center_x, self.viewport.center_y),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(vec![
                Span::styled("Zoom:    ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{:.2}x", self.viewport.zoom),
                    Style::default().fg(Color::Green),
                ),
            ]),
            Line::from(vec![
                Span::styled("Render:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}ms", self.render_time_ms),
                    Style::default().fg(Color::Magenta),
                ),
            ]),
        ];

        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }
}
