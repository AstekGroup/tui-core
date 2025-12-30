//! File preview component for displaying file contents.

use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use tui_core::action::Action;
use tui_core::components::Component;
use tui_core::Result;

/// Maximum file size to preview (1MB)
const MAX_PREVIEW_SIZE: u64 = 1024 * 1024;
/// Maximum lines to load
const MAX_LINES: usize = 500;

/// File preview component.
pub struct FilePreview {
    /// Current file path
    current_path: Option<PathBuf>,
    /// File content
    content: Vec<String>,
    /// Scroll offset
    scroll: u16,
    /// Is binary file
    is_binary: bool,
    /// Error message
    error: Option<String>,
    /// Is focused
    focused: bool,
    /// File type description
    file_type: String,
}

impl Default for FilePreview {
    fn default() -> Self {
        Self::new()
    }
}

impl FilePreview {
    /// Create a new file preview component.
    pub fn new() -> Self {
        Self {
            current_path: None,
            content: Vec::new(),
            scroll: 0,
            is_binary: false,
            error: None,
            focused: false,
            file_type: String::new(),
        }
    }

    /// Load and preview a file.
    pub fn preview(&mut self, path: &Path) {
        self.error = None;
        self.content.clear();
        self.scroll = 0;
        self.is_binary = false;
        self.current_path = Some(path.to_path_buf());

        // Check if it's a directory
        if path.is_dir() {
            self.file_type = "Directory".to_string();
            self.content = vec!["[Directory]".to_string()];
            if let Ok(entries) = fs::read_dir(path) {
                let count = entries.count();
                self.content.push(format!("{} items", count));
            }
            return;
        }

        // Get file metadata
        let metadata = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                self.error = Some(format!("Cannot read file: {}", e));
                return;
            }
        };

        // Check file size
        if metadata.len() > MAX_PREVIEW_SIZE {
            self.error = Some(format!(
                "File too large to preview ({} bytes)",
                metadata.len()
            ));
            return;
        }

        // Detect file type
        self.file_type = self.detect_file_type(path);

        // Try to read as text
        match fs::read(path) {
            Ok(bytes) => {
                // Check if binary
                if self.is_likely_binary(&bytes) {
                    self.is_binary = true;
                    self.content = vec![
                        "[Binary file]".to_string(),
                        format!("Size: {} bytes", bytes.len()),
                        format!("Type: {}", self.file_type),
                    ];
                } else {
                    // Convert to string
                    match String::from_utf8(bytes) {
                        Ok(text) => {
                            self.content = text
                                .lines()
                                .take(MAX_LINES)
                                .map(|s| s.to_string())
                                .collect();
                        }
                        Err(_) => {
                            self.is_binary = true;
                            self.content = vec!["[Cannot decode as UTF-8]".to_string()];
                        }
                    }
                }
            }
            Err(e) => {
                self.error = Some(format!("Cannot read file: {}", e));
            }
        }
    }

    /// Clear the preview.
    pub fn clear(&mut self) {
        self.current_path = None;
        self.content.clear();
        self.scroll = 0;
        self.error = None;
        self.is_binary = false;
        self.file_type.clear();
    }

    /// Check if bytes are likely binary content.
    fn is_likely_binary(&self, bytes: &[u8]) -> bool {
        // Check first 8KB for null bytes or high ratio of non-printable chars
        let check_len = bytes.len().min(8192);
        let sample = &bytes[..check_len];

        let null_count = sample.iter().filter(|&&b| b == 0).count();
        if null_count > 0 {
            return true;
        }

        let non_printable = sample
            .iter()
            .filter(|&&b| b < 32 && b != b'\n' && b != b'\r' && b != b'\t')
            .count();

        non_printable as f64 / check_len as f64 > 0.1
    }

    /// Detect file type based on extension and content.
    fn detect_file_type(&self, path: &Path) -> String {
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            match ext.to_lowercase().as_str() {
                "rs" => "Rust Source",
                "py" => "Python Script",
                "js" => "JavaScript",
                "ts" => "TypeScript",
                "jsx" | "tsx" => "React Component",
                "json" => "JSON Data",
                "yaml" | "yml" => "YAML Config",
                "toml" => "TOML Config",
                "md" => "Markdown",
                "txt" => "Plain Text",
                "html" => "HTML Document",
                "css" => "CSS Stylesheet",
                "sh" | "bash" => "Shell Script",
                "c" => "C Source",
                "cpp" | "cc" | "cxx" => "C++ Source",
                "h" | "hpp" => "C/C++ Header",
                "go" => "Go Source",
                "java" => "Java Source",
                "rb" => "Ruby Script",
                "php" => "PHP Script",
                "sql" => "SQL Script",
                "xml" => "XML Document",
                "svg" => "SVG Image",
                "png" | "jpg" | "jpeg" | "gif" | "bmp" => "Image",
                "mp3" | "wav" | "flac" | "ogg" => "Audio",
                "mp4" | "avi" | "mkv" | "mov" => "Video",
                "zip" | "tar" | "gz" | "7z" | "rar" => "Archive",
                "pdf" => "PDF Document",
                "exe" | "dll" | "so" | "dylib" => "Binary",
                _ => "Unknown",
            }
            .to_string()
        } else {
            "Unknown".to_string()
        }
    }

    /// Scroll down.
    pub fn scroll_down(&mut self, amount: u16) {
        let max_scroll = self.content.len().saturating_sub(10) as u16;
        self.scroll = self.scroll.saturating_add(amount).min(max_scroll);
    }

    /// Scroll up.
    pub fn scroll_up(&mut self, amount: u16) {
        self.scroll = self.scroll.saturating_sub(amount);
    }

    /// Scroll to top.
    pub fn scroll_to_top(&mut self) {
        self.scroll = 0;
    }

    /// Scroll to bottom.
    pub fn scroll_to_bottom(&mut self) {
        self.scroll = self.content.len().saturating_sub(10) as u16;
    }

    /// Get syntax highlighting style for a line.
    fn get_line_style(&self, line: &str) -> Style {
        let line_trimmed = line.trim();

        // Comments
        if line_trimmed.starts_with("//") || line_trimmed.starts_with('#') || line_trimmed.starts_with("--") {
            return Style::default().fg(Color::DarkGray);
        }

        // Keywords (basic highlighting)
        let keywords = ["fn", "let", "mut", "const", "pub", "use", "mod", "struct", "enum", "impl", "trait", "if", "else", "match", "for", "while", "loop", "return", "async", "await"];
        for keyword in keywords {
            if line_trimmed.starts_with(keyword) {
                return Style::default().fg(Color::Magenta);
            }
        }

        // Strings
        if line_trimmed.starts_with('"') || line_trimmed.starts_with('\'') {
            return Style::default().fg(Color::Green);
        }

        Style::default().fg(Color::White)
    }
}

impl Component for FilePreview {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        if !self.focused {
            return Ok(None);
        }

        match (key.modifiers, key.code) {
            (KeyModifiers::NONE, KeyCode::Down) | (KeyModifiers::NONE, KeyCode::Char('j')) => {
                self.scroll_down(1);
                Ok(None)
            }
            (KeyModifiers::NONE, KeyCode::Up) | (KeyModifiers::NONE, KeyCode::Char('k')) => {
                self.scroll_up(1);
                Ok(None)
            }
            (KeyModifiers::CONTROL, KeyCode::Char('d')) | (KeyModifiers::NONE, KeyCode::PageDown) => {
                self.scroll_down(10);
                Ok(None)
            }
            (KeyModifiers::CONTROL, KeyCode::Char('u')) | (KeyModifiers::NONE, KeyCode::PageUp) => {
                self.scroll_up(10);
                Ok(None)
            }
            (KeyModifiers::NONE, KeyCode::Home) | (KeyModifiers::NONE, KeyCode::Char('g')) => {
                self.scroll_to_top();
                Ok(None)
            }
            (KeyModifiers::SHIFT, KeyCode::Char('G')) | (KeyModifiers::NONE, KeyCode::End) => {
                self.scroll_to_bottom();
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

        let title = match &self.current_path {
            Some(path) => {
                let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
                format!(" Preview: {} ", name)
            }
            None => " Preview ".to_string(),
        };

        let block = Block::default()
            .title(title)
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));

        // Handle error
        if let Some(ref error) = self.error {
            let error_para = Paragraph::new(error.as_str())
                .style(Style::default().fg(Color::Red))
                .block(block);
            frame.render_widget(error_para, area);
            return;
        }

        // Handle empty
        if self.content.is_empty() {
            let empty_para = Paragraph::new("Select a file to preview")
                .style(Style::default().fg(Color::DarkGray))
                .block(block)
                .alignment(Alignment::Center);
            frame.render_widget(empty_para, area);
            return;
        }

        // Render content with line numbers
        let inner_height = area.height.saturating_sub(2) as usize;
        let lines: Vec<Line> = self
            .content
            .iter()
            .enumerate()
            .skip(self.scroll as usize)
            .take(inner_height)
            .map(|(i, line)| {
                let line_num = format!("{:4} ", i + 1);
                let style = self.get_line_style(line);
                Line::from(vec![
                    Span::styled(line_num, Style::default().fg(Color::DarkGray)),
                    Span::styled(line.clone(), style),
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

    fn help_text(&self) -> Option<Vec<(&str, &str)>> {
        Some(vec![
            ("j/↓", "Scroll down"),
            ("k/↑", "Scroll up"),
            ("Ctrl+d/PgDn", "Page down"),
            ("Ctrl+u/PgUp", "Page up"),
            ("g/Home", "Top"),
            ("G/End", "Bottom"),
        ])
    }
}
