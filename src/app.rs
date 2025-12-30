//! Application state and lifecycle management.
//!
//! The App struct is the central coordinator that manages:
//! - Application state
//! - Component orchestration
//! - Event handling
//! - The main run loop

use ratatui::prelude::*;
use tracing::{debug, info};

use crate::action::Action;
use crate::components::{Component, Dashboard, HelpPopup, StatusBar};
use crate::config::Config;
use crate::event::{Event, EventHandler};
use crate::tui::Tui;
use crate::Result;

/// Application state.
pub struct App {
    /// Application configuration
    config: Config,
    /// Whether the application should quit
    should_quit: bool,
    /// Whether the application is suspended
    suspended: bool,
    /// Main dashboard component
    dashboard: Dashboard,
    /// Status bar component
    status_bar: StatusBar,
    /// Help popup component
    help_popup: HelpPopup,
    /// Last terminal size
    last_size: (u16, u16),
}

impl App {
    /// Create a new application instance.
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            should_quit: false,
            suspended: false,
            dashboard: Dashboard::new(),
            status_bar: StatusBar::new(),
            help_popup: HelpPopup::new(),
            last_size: (0, 0),
        })
    }

    /// Run the application main loop.
    pub async fn run(&mut self) -> Result<()> {
        info!("Starting TUI application");

        // Initialize terminal
        let mut tui = Tui::new()?.with_mouse(self.config.mouse_enabled);
        tui.enter()?;

        // Initialize event handler
        let mut events = EventHandler::with_config(self.config.event_config());

        // Initialize components
        self.dashboard.init()?;

        // Update status bar
        self.status_bar.set_message("Ready | Press ? for help");

        // Main loop
        loop {
            // Handle events
            if let Some(event) = events.next().await {
                let action = self.handle_event(&event)?;

                if let Some(action) = action {
                    self.handle_action(&action)?;
                }
            }

            // Check if we should quit
            if self.should_quit {
                break;
            }

            // Handle suspension
            if self.suspended {
                tui.suspend()?;
                // Wait for resume signal
                self.suspended = false;
                tui.resume()?;
            }

            // Render
            tui.draw(|frame| self.render(frame))?;
        }

        // Cleanup
        tui.exit()?;
        info!("Application shutdown complete");
        Ok(())
    }

    /// Handle an incoming event.
    fn handle_event(&mut self, event: &Event) -> Result<Option<Action>> {
        debug!(?event, "Handling event");

        // Help popup takes priority when visible
        if self.help_popup.is_visible() {
            if let Some(action) = self.help_popup.handle_event(event)? {
                return Ok(Some(action));
            }
            // If help consumed the event, don't propagate
            if matches!(event, Event::Key(_)) {
                return Ok(None);
            }
        }

        // Convert event to action
        let action = match event {
            Event::Key(key) => {
                // Check for global key bindings first
                let action = Action::from_key_event(*key);
                match action {
                    Action::ToggleHelp => {
                        self.help_popup.toggle();
                        return Ok(None);
                    }
                    Action::Quit => return Ok(Some(Action::Quit)),
                    _ => {}
                }

                // Let dashboard handle the event
                self.dashboard.handle_event(event)?
            }
            Event::Tick => {
                // Update components on tick
                self.dashboard.on_tick()?;
                self.status_bar.on_tick()?;
                None
            }
            Event::Resize(w, h) => {
                self.last_size = (*w, *h);
                Some(Action::Resize(*w, *h))
            }
            Event::Render => Some(Action::Render),
            Event::FocusGained => Some(Action::FocusGained),
            Event::FocusLost => Some(Action::FocusLost),
            _ => None,
        };

        Ok(action)
    }

    /// Handle an action.
    fn handle_action(&mut self, action: &Action) -> Result<()> {
        debug!(?action, "Handling action");

        match action {
            Action::Quit => {
                self.should_quit = true;
            }
            Action::Suspend => {
                self.suspended = true;
            }
            Action::ToggleHelp => {
                self.help_popup.toggle();
            }
            Action::ToggleDebug => {
                self.config.debug = !self.config.debug;
                self.status_bar.set_message(if self.config.debug {
                    "Debug mode: ON"
                } else {
                    "Debug mode: OFF"
                });
            }
            Action::Notify(msg) => {
                self.status_bar.set_message(msg.clone());
            }
            Action::ClearNotify => {
                self.status_bar.clear_message();
            }
            Action::Resize(w, h) => {
                self.last_size = (*w, *h);
            }
            Action::FocusGained => {
                self.status_bar.set_message("Focus gained");
            }
            Action::FocusLost => {
                self.status_bar.set_message("Focus lost");
            }
            _ => {
                // Let components handle other actions
                self.dashboard.update(action)?;
            }
        }

        Ok(())
    }

    /// Render the application.
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        // Main layout: content + status bar
        let chunks = Layout::vertical([
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

        // Render main content area with border
        let content_block = ratatui::widgets::Block::default()
            .borders(ratatui::widgets::Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(" TUI Core ")
            .title_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

        let inner_area = content_block.inner(chunks[0]);
        frame.render_widget(content_block, chunks[0]);

        // Render dashboard in content area
        self.dashboard.render(frame, inner_area);

        // Render status bar
        self.status_bar.render(frame, chunks[1]);

        // Render help popup (on top of everything)
        self.help_popup.render(frame, area);

        // Render debug info if enabled
        if self.config.debug {
            self.render_debug(frame, area);
        }
    }

    /// Render debug information overlay.
    fn render_debug(&self, frame: &mut Frame, area: Rect) {
        let debug_text = format!(
            "Size: {}x{} | FPS: ~60",
            self.last_size.0, self.last_size.1
        );

        let debug_paragraph = ratatui::widgets::Paragraph::new(debug_text)
            .style(Style::default().fg(Color::Yellow).bg(Color::Black));

        // Position at top-right corner
        let debug_area = Rect {
            x: area.width.saturating_sub(30),
            y: 0,
            width: 30,
            height: 1,
        };

        frame.render_widget(debug_paragraph, debug_area);
    }

    /// Check if the application should quit.
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Request the application to quit.
    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
