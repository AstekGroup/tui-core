//! Breadcrumb component showing current path.

use std::path::Path;

use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use tui_core::components::Component;

/// Breadcrumb component.
pub struct Breadcrumb {
    /// Current path segments
    segments: Vec<String>,
    /// Full path string
    full_path: String,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    /// Create a new breadcrumb.
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
            full_path: String::new(),
        }
    }

    /// Update the path.
    pub fn update(&mut self, path: &Path) {
        self.full_path = path.to_string_lossy().to_string();
        self.segments = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();
    }
}

impl Component for Breadcrumb {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let path_display = if self.full_path.is_empty() {
            "~".to_string()
        } else {
            // Truncate if too long
            let max_len = area.width.saturating_sub(4) as usize;
            if self.full_path.len() > max_len {
                format!("...{}", &self.full_path[self.full_path.len() - max_len + 3..])
            } else {
                self.full_path.clone()
            }
        };

        // Create styled spans for path segments
        let mut spans = vec![Span::styled("📂 ", Style::default().fg(Color::Yellow))];

        for (i, segment) in self.segments.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled(" / ", Style::default().fg(Color::DarkGray)));
            }

            let style = if i == self.segments.len() - 1 {
                // Last segment (current directory) - highlighted
                Style::default().fg(Color::Cyan).bold()
            } else {
                Style::default().fg(Color::White)
            };

            spans.push(Span::styled(segment.clone(), style));
        }

        let line = Line::from(spans);

        let block = Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(Color::DarkGray));

        let paragraph = Paragraph::new(line)
            .block(block)
            .style(Style::default().bg(Color::Black));

        frame.render_widget(paragraph, area);
    }
}
