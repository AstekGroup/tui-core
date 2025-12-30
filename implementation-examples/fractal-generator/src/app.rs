//! Fractal Generator Application

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use tracing::info;

use tui_core::components::{Component, HelpPopup, StatusBar};
use tui_core::event::{Event, EventHandler};
use tui_core::tui::Tui;
use tui_core::Result;

use crate::components::{ControlPanel, FractalCanvas, InfoPanel};
use crate::fractals::FractalType;

/// Active panel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePanel {
    Canvas,
    Controls,
}

impl ActivePanel {
    fn toggle(&self) -> Self {
        match self {
            ActivePanel::Canvas => ActivePanel::Controls,
            ActivePanel::Controls => ActivePanel::Canvas,
        }
    }
}

/// Fractal Generator Application
pub struct FractalApp {
    /// Should quit
    should_quit: bool,
    /// Fractal canvas
    canvas: FractalCanvas,
    /// Control panel
    controls: ControlPanel,
    /// Info panel
    info: InfoPanel,
    /// Status bar
    status_bar: StatusBar,
    /// Help popup
    help_popup: HelpPopup,
    /// Active panel
    active_panel: ActivePanel,
    /// Last render time
    last_render_time: Instant,
}

impl FractalApp {
    /// Create a new fractal generator app
    pub fn new() -> Result<Self> {
        let mut status_bar = StatusBar::new();
        status_bar.set_message("Press ? for help | Tab to switch panels | q to quit");

        let mut help_popup = HelpPopup::new();
        help_popup.set_entries(vec![
            ("q / Ctrl+c".into(), "Quit".into()),
            ("?".into(), "Toggle help".into()),
            ("Tab".into(), "Switch panel".into()),
            ("r".into(), "Reset view".into()),
            ("".into(), "".into()),
            ("--- Canvas Navigation ---".into(), "".into()),
            ("Arrow keys / hjkl".into(), "Pan view".into()),
            ("+ / =".into(), "Zoom in".into()),
            ("- / _".into(), "Zoom out".into()),
            ("".into(), "".into()),
            ("--- Controls ---".into(), "".into()),
            ("j / Down".into(), "Next setting".into()),
            ("k / Up".into(), "Previous setting".into()),
            ("l / Right".into(), "Increase value".into()),
            ("h / Left".into(), "Decrease value".into()),
            ("".into(), "".into()),
            ("--- Fractals ---".into(), "".into()),
            ("1".into(), "Mandelbrot".into()),
            ("2".into(), "Julia".into()),
            ("3".into(), "Burning Ship".into()),
            ("4".into(), "Sierpinski".into()),
        ]);

        Ok(Self {
            should_quit: false,
            canvas: FractalCanvas::new(),
            controls: ControlPanel::new(),
            info: InfoPanel::new(),
            status_bar,
            help_popup,
            active_panel: ActivePanel::Canvas,
            last_render_time: Instant::now(),
        })
    }

    /// Run the application
    pub async fn run(&mut self) -> Result<()> {
        info!("Starting Fractal Generator");

        let mut tui = Tui::new()?;
        tui.enter()?;

        let mut events = EventHandler::new();

        // Main loop
        loop {
            if let Some(event) = events.next().await {
                self.handle_event(&event)?;
            }

            if self.should_quit {
                break;
            }

            // Measure render time
            let start = Instant::now();
            tui.draw(|frame| self.render(frame))?;
            self.info.set_render_time(start.elapsed().as_millis());
        }

        tui.exit()?;
        info!("Fractal Generator shutdown");
        Ok(())
    }

    /// Handle an event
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
                // Update info panel
                self.info.update(self.canvas.viewport, self.canvas.description());
            }
            Event::Resize(_, _) => {
                self.canvas.mark_dirty();
            }
            _ => {}
        }

        Ok(())
    }

    /// Handle key events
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
            (KeyModifiers::NONE, KeyCode::Char('r')) => {
                self.canvas.reset();
                self.status_bar.set_message("View reset");
                return Ok(());
            }
            // Quick fractal switching
            (KeyModifiers::NONE, KeyCode::Char('1')) => {
                self.set_fractal(FractalType::Mandelbrot);
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Char('2')) => {
                self.set_fractal(FractalType::Julia);
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Char('3')) => {
                self.set_fractal(FractalType::BurningShip);
                return Ok(());
            }
            (KeyModifiers::NONE, KeyCode::Char('4')) => {
                self.set_fractal(FractalType::Sierpinski);
                return Ok(());
            }
            _ => {}
        }

        // Panel-specific keys
        match self.active_panel {
            ActivePanel::Canvas => self.handle_canvas_keys(key),
            ActivePanel::Controls => self.handle_control_keys(key),
        }

        Ok(())
    }

    /// Handle canvas-specific keys
    fn handle_canvas_keys(&mut self, key: KeyEvent) {
        match key.code {
            // Pan
            KeyCode::Left | KeyCode::Char('h') => {
                self.canvas.pan(-1.0, 0.0);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.canvas.pan(1.0, 0.0);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.canvas.pan(0.0, -1.0);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.canvas.pan(0.0, 1.0);
            }
            // Zoom
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.canvas.zoom_in();
                self.status_bar.set_message(format!("Zoom: {:.1}x", self.canvas.viewport.zoom));
            }
            KeyCode::Char('-') | KeyCode::Char('_') => {
                self.canvas.zoom_out();
                self.status_bar.set_message(format!("Zoom: {:.1}x", self.canvas.viewport.zoom));
            }
            _ => {}
        }
    }

    /// Handle control panel keys
    fn handle_control_keys(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.controls.select_prev();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.controls.select_next();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                let needs_recalc = self.controls.increase();
                self.sync_from_controls(needs_recalc);
            }
            KeyCode::Left | KeyCode::Char('h') => {
                let needs_recalc = self.controls.decrease();
                self.sync_from_controls(needs_recalc);
            }
            _ => {}
        }
    }

    /// Sync canvas from control panel
    fn sync_from_controls(&mut self, needs_recalc: bool) {
        // Always sync fractal type
        if self.canvas.fractal_type != self.controls.fractal_type {
            self.canvas.set_fractal_type(self.controls.fractal_type);
            self.status_bar.set_message(format!("Fractal: {}", self.controls.fractal_type.name()));
        }

        // Sync palette
        self.canvas.set_palette(self.controls.palette);

        // Sync iterations
        self.canvas.set_max_iter(self.controls.max_iter);

        // Sync Julia preset
        let (name, r, im) = self.controls.julia_preset();
        self.canvas.set_julia_constant(r, im);

        if needs_recalc {
            self.canvas.mark_dirty();
        }
    }

    /// Set fractal type directly
    fn set_fractal(&mut self, fractal_type: FractalType) {
        self.canvas.set_fractal_type(fractal_type);
        self.controls.fractal_type = fractal_type;
        self.status_bar.set_message(format!("Fractal: {}", fractal_type.name()));
    }

    /// Switch active panel
    fn switch_panel(&mut self) {
        self.active_panel = self.active_panel.toggle();

        match self.active_panel {
            ActivePanel::Canvas => {
                self.canvas.focused = true;
                self.controls.set_focused(false);
                self.status_bar.set_message("Canvas | Arrow keys to pan, +/- to zoom");
            }
            ActivePanel::Controls => {
                self.canvas.focused = false;
                self.controls.set_focused(true);
                self.status_bar.set_message("Controls | ←/→ to change values");
            }
        }
    }

    /// Render the application
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        // Main layout
        let main_chunks = Layout::vertical([
            Constraint::Min(0),     // Content
            Constraint::Length(1),  // Status bar
        ])
        .split(area);

        // Content layout: canvas + sidebar
        let content_chunks = Layout::horizontal([
            Constraint::Min(40),      // Canvas
            Constraint::Length(35),   // Sidebar
        ])
        .split(main_chunks[0]);

        // Sidebar layout
        let sidebar_chunks = Layout::vertical([
            Constraint::Length(8),   // Controls
            Constraint::Length(7),   // Info
            Constraint::Min(0),      // Spacer
        ])
        .split(content_chunks[1]);

        // Render canvas
        frame.render_widget(&mut self.canvas, content_chunks[0]);

        // Render controls
        self.controls.render(frame, sidebar_chunks[0]);

        // Render info
        self.info.render(frame, sidebar_chunks[1]);

        // Render status bar
        self.status_bar.render(frame, main_chunks[1]);

        // Render help popup
        self.help_popup.render(frame, area);
    }
}
