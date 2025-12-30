//! File tree component for navigating the filesystem.

use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use tui_core::action::Action;
use tui_core::components::Component;
use tui_core::Result;

/// Represents a file or directory entry.
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub size: u64,
}

impl FileEntry {
    pub fn from_path(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let name = path.file_name()?.to_string_lossy().to_string();

        Some(Self {
            path: path.to_path_buf(),
            name: name.clone(),
            is_dir: metadata.is_dir(),
            is_hidden: name.starts_with('.'),
            size: metadata.len(),
        })
    }
}

/// File tree component.
pub struct FileTree {
    /// Current directory
    current_dir: PathBuf,
    /// List of entries in current directory
    entries: Vec<FileEntry>,
    /// List state for selection
    list_state: ListState,
    /// Show hidden files
    show_hidden: bool,
    /// Is component focused
    focused: bool,
    /// Error message if any
    error: Option<String>,
}

impl Default for FileTree {
    fn default() -> Self {
        Self::new()
    }
}

impl FileTree {
    /// Create a new file tree starting at the current directory.
    pub fn new() -> Self {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let mut tree = Self {
            current_dir: current_dir.clone(),
            entries: Vec::new(),
            list_state: ListState::default(),
            show_hidden: false,
            focused: true,
            error: None,
        };
        tree.load_directory(&current_dir);
        tree
    }

    /// Create a new file tree starting at the specified directory.
    pub fn with_path(path: PathBuf) -> Self {
        let mut tree = Self {
            current_dir: path.clone(),
            entries: Vec::new(),
            list_state: ListState::default(),
            show_hidden: false,
            focused: true,
            error: None,
        };
        tree.load_directory(&path);
        tree
    }

    /// Load entries from a directory.
    pub fn load_directory(&mut self, path: &Path) {
        self.error = None;
        self.entries.clear();

        match fs::read_dir(path) {
            Ok(read_dir) => {
                let mut entries: Vec<FileEntry> = read_dir
                    .filter_map(|entry| entry.ok())
                    .filter_map(|entry| FileEntry::from_path(&entry.path()))
                    .filter(|entry| self.show_hidden || !entry.is_hidden)
                    .collect();

                // Sort: directories first, then by name
                entries.sort_by(|a, b| {
                    match (a.is_dir, b.is_dir) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    }
                });

                self.entries = entries;
                self.current_dir = path.to_path_buf();

                // Select first entry if available
                if !self.entries.is_empty() {
                    self.list_state.select(Some(0));
                } else {
                    self.list_state.select(None);
                }
            }
            Err(e) => {
                self.error = Some(format!("Cannot read directory: {}", e));
            }
        }
    }

    /// Get the currently selected entry.
    pub fn selected_entry(&self) -> Option<&FileEntry> {
        self.list_state.selected().and_then(|i| self.entries.get(i))
    }

    /// Get the current directory.
    pub fn current_dir(&self) -> &Path {
        &self.current_dir
    }

    /// Navigate into the selected directory or open file.
    pub fn enter(&mut self) -> Option<PathBuf> {
        if let Some(entry) = self.selected_entry().cloned() {
            if entry.is_dir {
                self.load_directory(&entry.path);
                None
            } else {
                Some(entry.path)
            }
        } else {
            None
        }
    }

    /// Go up to parent directory.
    pub fn go_up(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            let parent = parent.to_path_buf();
            self.load_directory(&parent);
        }
    }

    /// Move selection down.
    pub fn select_next(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= self.entries.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    /// Move selection up.
    pub fn select_prev(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.entries.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    /// Go to first entry.
    pub fn select_first(&mut self) {
        if !self.entries.is_empty() {
            self.list_state.select(Some(0));
        }
    }

    /// Go to last entry.
    pub fn select_last(&mut self) {
        if !self.entries.is_empty() {
            self.list_state.select(Some(self.entries.len() - 1));
        }
    }

    /// Toggle hidden files visibility.
    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
        let current = self.current_dir.clone();
        self.load_directory(&current);
    }

    /// Refresh current directory.
    pub fn refresh(&mut self) {
        let current = self.current_dir.clone();
        self.load_directory(&current);
    }

    /// Get file icon based on type.
    fn get_icon(&self, entry: &FileEntry) -> &'static str {
        if entry.is_dir {
            "📁"
        } else {
            match entry.path.extension().and_then(|e| e.to_str()) {
                Some("rs") => "🦀",
                Some("py") => "🐍",
                Some("js" | "ts" | "jsx" | "tsx") => "📜",
                Some("json" | "yaml" | "yml" | "toml") => "⚙️",
                Some("md" | "txt" | "doc" | "docx") => "📄",
                Some("png" | "jpg" | "jpeg" | "gif" | "svg") => "🖼️",
                Some("mp3" | "wav" | "flac" | "ogg") => "🎵",
                Some("mp4" | "avi" | "mkv" | "mov") => "🎬",
                Some("zip" | "tar" | "gz" | "7z" | "rar") => "📦",
                Some("exe" | "app" | "bin") => "⚡",
                Some("sh" | "bash" | "zsh") => "🐚",
                Some("html" | "css") => "🌐",
                Some("sql" | "db") => "🗃️",
                _ => "📄",
            }
        }
    }
}

impl Component for FileTree {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        match (key.modifiers, key.code) {
            // Navigation
            (KeyModifiers::NONE, KeyCode::Down) | (KeyModifiers::NONE, KeyCode::Char('j')) => {
                self.select_next();
                Ok(None)
            }
            (KeyModifiers::NONE, KeyCode::Up) | (KeyModifiers::NONE, KeyCode::Char('k')) => {
                self.select_prev();
                Ok(None)
            }
            (KeyModifiers::NONE, KeyCode::Home) | (KeyModifiers::NONE, KeyCode::Char('g')) => {
                self.select_first();
                Ok(None)
            }
            (KeyModifiers::SHIFT, KeyCode::Char('G')) | (KeyModifiers::NONE, KeyCode::End) => {
                self.select_last();
                Ok(None)
            }

            // Enter directory / open file
            (KeyModifiers::NONE, KeyCode::Enter) | (KeyModifiers::NONE, KeyCode::Char('l')) | (KeyModifiers::NONE, KeyCode::Right) => {
                self.enter();
                Ok(None)
            }

            // Go up
            (KeyModifiers::NONE, KeyCode::Backspace) | (KeyModifiers::NONE, KeyCode::Char('h')) | (KeyModifiers::NONE, KeyCode::Left) => {
                self.go_up();
                Ok(None)
            }

            // Toggle hidden
            (KeyModifiers::NONE, KeyCode::Char('.')) => {
                self.toggle_hidden();
                Ok(None)
            }

            // Refresh
            (KeyModifiers::NONE, KeyCode::Char('r')) | (KeyModifiers::CONTROL, KeyCode::Char('r')) => {
                self.refresh();
                Ok(None)
            }

            _ => Ok(None),
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let border_color = if self.focused {
            Color::Cyan
        } else {
            Color::DarkGray
        };

        let block = Block::default()
            .title(format!(" Files ({}) ", self.entries.len()))
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));

        if let Some(ref error) = self.error {
            let error_text = ratatui::widgets::Paragraph::new(error.as_str())
                .style(Style::default().fg(Color::Red))
                .block(block);
            frame.render_widget(error_text, area);
            return;
        }

        let items: Vec<ListItem> = self
            .entries
            .iter()
            .map(|entry| {
                let icon = self.get_icon(entry);
                let name = if entry.is_dir {
                    format!("{} {}/", icon, entry.name)
                } else {
                    format!("{} {}", icon, entry.name)
                };

                let style = if entry.is_dir {
                    Style::default().fg(Color::Blue).bold()
                } else if entry.is_hidden {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default().fg(Color::White)
                };

                ListItem::new(Line::from(Span::styled(name, style)))
            })
            .collect();

        let list = List::new(items)
            .block(block)
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶ ");

        frame.render_stateful_widget(list, area, &mut self.list_state.clone());
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn help_text(&self) -> Option<Vec<(&str, &str)>> {
        Some(vec![
            ("j/↓", "Move down"),
            ("k/↑", "Move up"),
            ("Enter/l/→", "Open/Enter"),
            ("Backspace/h/←", "Go up"),
            (".", "Toggle hidden"),
            ("r", "Refresh"),
            ("g/Home", "First"),
            ("G/End", "Last"),
        ])
    }
}
