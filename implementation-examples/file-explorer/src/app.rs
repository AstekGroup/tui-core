//! File Explorer Application

use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use tracing::info;

use tui_core::components::{Component, HelpPopup, StatusBar};
use tui_core::event::{Event, EventHandler};
use tui_core::tui::Tui;
use tui_core::Result;

use crate::components::{Breadcrumb, FileInfo, FilePreview, FileTree};

/// Active panel in the explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePanel {
    Tree,
    Preview,
}

impl ActivePanel {
    fn toggle(&self) -> Self {
        match self {
            ActivePanel::Tree => ActivePanel::Preview,
            ActivePanel::Preview => ActivePanel::Tree,
        }
    }
}

/// File Explorer Application.
pub struct FileExplorerApp {
    /// Should quit
    should_quit: bool,
    /// File tree component
    file_tree: FileTree,
    /// File preview component
    file_preview: FilePreview,
    /// File info component
    file_info: FileInfo,
    /// Breadcrumb component
    breadcrumb: Breadcrumb,
    /// Status bar
    status_bar: StatusBar,
    /// Help popup
    help_popup: HelpPopup,
    /// Active panel
    active_panel: ActivePanel,
}

impl FileExplorerApp {
    /// Create a new file explorer app.
    pub fn new(start_dir: Option<PathBuf>) -> Result<Self> {
        let start_dir = start_dir.unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
        });

        let mut file_tree = FileTree::with_path(start_dir.clone());
        file_tree.set_focused(true);

        let mut breadcrumb = Breadcrumb::new();
        breadcrumb.update(&start_dir);

        let mut status_bar = StatusBar::new();
        status_bar.set_message("Press ? for help | Tab to switch panels | q to quit");

        let mut help_popup = HelpPopup::new();
        help_popup.set_entries(vec![
            ("q / Ctrl+c".into(), "Quit".into()),
            ("?".into(), "Toggle help".into()),
            ("Tab".into(), "Switch panel".into()),
            ("".into(), "".into()),
            ("--- Navigation ---".into(), "".into()),
            ("j / Down".into(), "Move down".into()),
            ("k / Up".into(), "Move up".into()),
            ("Enter / l / Right".into(), "Open/Enter directory".into()),
            ("Backspace / h / Left".into(), "Go to parent".into()),
            ("g / Home".into(), "Go to first item".into()),
            ("G / End".into(), "Go to last item".into()),
            ("".into(), "".into()),
            ("--- File Tree ---".into(), "".into()),
            (".".into(), "Toggle hidden files".into()),
            ("r".into(), "Refresh".into()),
            ("".into(), "".into()),
            ("--- Preview ---".into(), "".into()),
            ("Ctrl+d / PgDn".into(), "Page down".into()),
            ("Ctrl+u / PgUp".into(), "Page up".into()),
        ]);

        Ok(Self {
            should_quit: false,
            file_tree,
            file_preview: FilePreview::new(),
            file_info: FileInfo::new(),
            breadcrumb,
            status_bar,
            help_popup,
            active_panel: ActivePanel::Tree,
        })
    }

    /// Run the application.
    pub async fn run(&mut self) -> Result<()> {
        info!("Starting File Explorer");

        // Initialize terminal
        let mut tui = Tui::new()?.with_mouse(true);
        tui.enter()?;

        // Initialize event handler
        let mut events = EventHandler::new();

        // Initial preview update
        self.update_preview();

        // Main loop
        loop {
            // Handle events
            if let Some(event) = events.next().await {
                self.handle_event(&event)?;
            }

            if self.should_quit {
                break;
            }

            // Render
            tui.draw(|frame| self.render(frame))?;
        }

        tui.exit()?;
        info!("File Explorer shutdown");
        Ok(())
    }

    /// Handle an event.
    fn handle_event(&mut self, event: &Event) -> Result<()> {
        // Help popup takes priority
        if self.help_popup.is_visible() {
            if let Event::Key(key) = event {
                self.help_popup.handle_key_event(*key)?;
            }
            return Ok(());
        }

        match event {
            Event::Key(key) => self.handle_key_event(*key)?,
            Event::Tick => {
                // Update preview if selection changed
                self.update_preview();
            }
            Event::Resize(_, _) => {}
            _ => {}
        }

        Ok(())
    }

    /// Handle key events.
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        // Global keys
        match (key.modifiers, key.code) {
            (KeyModifiers::NONE, KeyCode::Char('q')) | (KeyModifiers::CONTROL, KeyCode::Char('c')) => {
                self.should_quit = true;
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Char('?')) => {
                self.help_popup.toggle();
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Tab) => {
                self.switch_panel();
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Esc) => {
                if self.help_popup.is_visible() {
                    self.help_popup.toggle();
                }
                return Ok(());
            }
            _ => {}
        }

        // Delegate to active panel
        match self.active_panel {
            ActivePanel::Tree => {
                self.file_tree.handle_key_event(key)?;
                self.update_preview();
            }
            ActivePanel::Preview => {
                self.file_preview.handle_key_event(key)?;
            }
        }

        Ok(())
    }

    /// Switch active panel.
    fn switch_panel(&mut self) {
        self.active_panel = self.active_panel.toggle();

        match self.active_panel {
            ActivePanel::Tree => {
                self.file_tree.set_focused(true);
                self.file_preview.set_focused(false);
                self.status_bar.set_message("File Tree | Tab to switch | ? for help");
            }
            ActivePanel::Preview => {
                self.file_tree.set_focused(false);
                self.file_preview.set_focused(true);
                self.status_bar.set_message("Preview | Tab to switch | ? for help");
            }
        }
    }

    /// Update preview based on current selection.
    fn update_preview(&mut self) {
        // Update breadcrumb
        self.breadcrumb.update(self.file_tree.current_dir());

        // Update preview and info
        if let Some(entry) = self.file_tree.selected_entry() {
            self.file_preview.preview(&entry.path);
            self.file_info.update(&entry.path);
        } else {
            self.file_preview.clear();
            self.file_info.clear();
        }
    }

    /// Render the application.
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        // Main layout: breadcrumb + content + status bar
        let main_chunks = Layout::vertical([
            Constraint::Length(2),  // Breadcrumb
            Constraint::Min(0),     // Content
            Constraint::Length(1),  // Status bar
        ])
        .split(area);

        // Render breadcrumb
        self.breadcrumb.render(frame, main_chunks[0]);

        // Content layout: tree (40%) + right panel (60%)
        let content_chunks = Layout::horizontal([
            Constraint::Percentage(40),
            Constraint::Percentage(60),
        ])
        .split(main_chunks[1]);

        // Render file tree
        self.file_tree.render(frame, content_chunks[0]);

        // Right panel: preview + info
        let right_chunks = Layout::vertical([
            Constraint::Min(10),      // Preview
            Constraint::Length(10),   // Info
        ])
        .split(content_chunks[1]);

        // Render preview
        self.file_preview.render(frame, right_chunks[0]);

        // Render file info
        self.file_info.render(frame, right_chunks[1]);

        // Render status bar
        self.status_bar.render(frame, main_chunks[2]);

        // Render help popup (on top)
        self.help_popup.render(frame, area);
    }
}
