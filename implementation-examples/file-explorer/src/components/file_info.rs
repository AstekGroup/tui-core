//! File info component displaying file metadata.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use humansize::{format_size, BINARY};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use tui_core::components::Component;

/// File info component.
pub struct FileInfo {
    /// Current file path
    current_path: Option<PathBuf>,
    /// File metadata lines
    info_lines: Vec<(String, String)>,
    /// Is focused
    focused: bool,
}

impl Default for FileInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl FileInfo {
    /// Create a new file info component.
    pub fn new() -> Self {
        Self {
            current_path: None,
            info_lines: Vec::new(),
            focused: false,
        }
    }

    /// Update info for a path.
    pub fn update(&mut self, path: &Path) {
        self.current_path = Some(path.to_path_buf());
        self.info_lines.clear();

        // Get metadata
        let metadata = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                self.info_lines.push(("Error".to_string(), e.to_string()));
                return;
            }
        };

        // Type
        let file_type = if metadata.is_dir() {
            "Directory"
        } else if metadata.is_symlink() {
            "Symlink"
        } else {
            "File"
        };
        self.info_lines.push(("Type".to_string(), file_type.to_string()));

        // Size
        let size = format_size(metadata.len(), BINARY);
        self.info_lines.push(("Size".to_string(), size));

        // Permissions
        let perms = metadata.permissions();
        let mode = perms.mode();
        let perm_str = format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { 'r' } else { '-' },
            if mode & 0o200 != 0 { 'w' } else { '-' },
            if mode & 0o100 != 0 { 'x' } else { '-' },
            if mode & 0o040 != 0 { 'r' } else { '-' },
            if mode & 0o020 != 0 { 'w' } else { '-' },
            if mode & 0o010 != 0 { 'x' } else { '-' },
            if mode & 0o004 != 0 { 'r' } else { '-' },
            if mode & 0o002 != 0 { 'w' } else { '-' },
            if mode & 0o001 != 0 { 'x' } else { '-' },
        );
        self.info_lines.push(("Perms".to_string(), perm_str));

        // Modified time
        if let Ok(modified) = metadata.modified() {
            let datetime: DateTime<Local> = modified.into();
            self.info_lines.push((
                "Modified".to_string(),
                datetime.format("%Y-%m-%d %H:%M").to_string(),
            ));
        }

        // Created time
        if let Ok(created) = metadata.created() {
            let datetime: DateTime<Local> = created.into();
            self.info_lines.push((
                "Created".to_string(),
                datetime.format("%Y-%m-%d %H:%M").to_string(),
            ));
        }

        // Accessed time
        if let Ok(accessed) = metadata.accessed() {
            let datetime: DateTime<Local> = accessed.into();
            self.info_lines.push((
                "Accessed".to_string(),
                datetime.format("%Y-%m-%d %H:%M").to_string(),
            ));
        }

        // Extension
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            self.info_lines.push(("Extension".to_string(), ext.to_string()));
        }

        // Symlink target
        if metadata.is_symlink() {
            if let Ok(target) = fs::read_link(path) {
                self.info_lines.push((
                    "Target".to_string(),
                    target.to_string_lossy().to_string(),
                ));
            }
        }
    }

    /// Clear the info.
    pub fn clear(&mut self) {
        self.current_path = None;
        self.info_lines.clear();
    }
}

impl Component for FileInfo {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let border_color = if self.focused {
            Color::Cyan
        } else {
            Color::DarkGray
        };

        let block = Block::default()
            .title(" Info ")
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));

        if self.info_lines.is_empty() {
            let empty_para = Paragraph::new("No file selected")
                .style(Style::default().fg(Color::DarkGray))
                .block(block);
            frame.render_widget(empty_para, area);
            return;
        }

        let lines: Vec<Line> = self
            .info_lines
            .iter()
            .map(|(key, value)| {
                Line::from(vec![
                    Span::styled(
                        format!("{:10}", key),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::styled(value.clone(), Style::default().fg(Color::White)),
                ])
            })
            .collect();

        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }
}
