//! Control panel component for fractal settings

use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use crate::fractals::{ColorPalette, FractalType, Julia};

/// Control panel for fractal settings
pub struct ControlPanel {
    /// Current fractal type
    pub fractal_type: FractalType,
    /// Current palette
    pub palette: ColorPalette,
    /// Max iterations
    pub max_iter: u32,
    /// Julia preset index
    pub julia_preset_idx: usize,
    /// Selected control item
    selected: usize,
    /// Is focused
    focused: bool,
    /// List state
    list_state: ListState,
}

impl Default for ControlPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl ControlPanel {
    /// Create a new control panel
    pub fn new() -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            fractal_type: FractalType::Mandelbrot,
            palette: ColorPalette::Classic,
            max_iter: 100,
            julia_preset_idx: 0,
            selected: 0,
            focused: false,
            list_state,
        }
    }

    /// Number of control items
    const NUM_ITEMS: usize = 4;

    /// Select next item
    pub fn select_next(&mut self) {
        self.selected = (self.selected + 1) % Self::NUM_ITEMS;
        self.list_state.select(Some(self.selected));
    }

    /// Select previous item
    pub fn select_prev(&mut self) {
        self.selected = if self.selected == 0 {
            Self::NUM_ITEMS - 1
        } else {
            self.selected - 1
        };
        self.list_state.select(Some(self.selected));
    }

    /// Increase current value
    pub fn increase(&mut self) -> bool {
        match self.selected {
            0 => {
                self.fractal_type = self.fractal_type.next();
                true
            }
            1 => {
                self.palette = self.palette.next();
                false // Palette change doesn't need recalc
            }
            2 => {
                self.max_iter = (self.max_iter + 50).min(1000);
                true
            }
            3 => {
                let presets = Julia::presets();
                self.julia_preset_idx = (self.julia_preset_idx + 1) % presets.len();
                self.fractal_type == FractalType::Julia
            }
            _ => false,
        }
    }

    /// Decrease current value
    pub fn decrease(&mut self) -> bool {
        match self.selected {
            0 => {
                self.fractal_type = self.fractal_type.prev();
                true
            }
            1 => {
                self.palette = self.palette.prev();
                false
            }
            2 => {
                self.max_iter = (self.max_iter.saturating_sub(50)).max(10);
                true
            }
            3 => {
                let presets = Julia::presets();
                self.julia_preset_idx = if self.julia_preset_idx == 0 {
                    presets.len() - 1
                } else {
                    self.julia_preset_idx - 1
                };
                self.fractal_type == FractalType::Julia
            }
            _ => false,
        }
    }

    /// Get current Julia preset
    pub fn julia_preset(&self) -> (&'static str, f64, f64) {
        Julia::presets()[self.julia_preset_idx]
    }

    /// Set focused state
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Check if focused
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Render the control panel
    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let border_color = if self.focused {
            Color::Cyan
        } else {
            Color::DarkGray
        };

        let block = Block::default()
            .title(" Controls ")
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));

        let julia_preset = self.julia_preset();

        let items = vec![
            self.create_item("Fractal", self.fractal_type.name(), 0),
            self.create_item("Palette", self.palette.name(), 1),
            self.create_item("Iterations", &self.max_iter.to_string(), 2),
            self.create_item("Julia Preset", julia_preset.0, 3),
        ];

        let list = List::new(items)
            .block(block)
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶ ");

        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    /// Create a list item
    fn create_item(&self, label: &str, value: &str, idx: usize) -> ListItem<'static> {
        let style = if idx == self.selected && self.focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };

        let line = Line::from(vec![
            Span::styled(format!("{:12}", label), Style::default().fg(Color::DarkGray)),
            Span::styled(" ◀ ", Style::default().fg(Color::Cyan)),
            Span::styled(format!("{:^12}", value), style),
            Span::styled(" ▶", Style::default().fg(Color::Cyan)),
        ]);

        ListItem::new(line)
    }
}
