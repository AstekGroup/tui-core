//! Dashboard component.
//!
//! A sample dashboard component demonstrating various widgets and layouts.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::{
    Block, Borders, Gauge, LineGauge, List, ListItem, ListState, Paragraph, Sparkline, Tabs,
};

use super::Component;
use crate::action::Action;
use crate::Result;

/// Dashboard tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DashboardTab {
    #[default]
    Overview,
    Stats,
    Logs,
}

impl DashboardTab {
    fn titles() -> Vec<&'static str> {
        vec!["Overview", "Stats", "Logs"]
    }

    fn index(&self) -> usize {
        match self {
            DashboardTab::Overview => 0,
            DashboardTab::Stats => 1,
            DashboardTab::Logs => 2,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            0 => DashboardTab::Overview,
            1 => DashboardTab::Stats,
            2 => DashboardTab::Logs,
            _ => DashboardTab::Overview,
        }
    }

    fn next(&self) -> Self {
        Self::from_index((self.index() + 1) % 3)
    }

    fn prev(&self) -> Self {
        Self::from_index((self.index() + 2) % 3)
    }
}

/// Dashboard component.
pub struct Dashboard {
    /// Current tab
    current_tab: DashboardTab,
    /// Is component focused
    focused: bool,
    /// Sample data for sparkline
    sparkline_data: Vec<u64>,
    /// Sample progress value
    progress: f64,
    /// Log messages
    logs: Vec<String>,
    /// Log list state
    log_state: ListState,
    /// Tick counter for animations
    tick_count: u64,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Dashboard {
    /// Create a new dashboard.
    pub fn new() -> Self {
        Self {
            current_tab: DashboardTab::Overview,
            focused: true,
            sparkline_data: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 8, 7, 6, 5, 4, 3, 2, 1],
            progress: 0.0,
            logs: vec![
                "[INFO] Application started".into(),
                "[INFO] Loading configuration...".into(),
                "[INFO] Configuration loaded".into(),
                "[DEBUG] Initializing components".into(),
                "[INFO] Ready".into(),
            ],
            log_state: ListState::default(),
            tick_count: 0,
        }
    }

    /// Add a log message.
    pub fn add_log(&mut self, message: impl Into<String>) {
        self.logs.push(message.into());
        // Auto-scroll to bottom
        self.log_state.select(Some(self.logs.len().saturating_sub(1)));
    }

    /// Render the tabs bar.
    fn render_tabs(&self, frame: &mut Frame, area: Rect) {
        let titles: Vec<Line> = DashboardTab::titles()
            .iter()
            .map(|t| Line::from(*t))
            .collect();

        let tabs = Tabs::new(titles)
            .block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
            .select(self.current_tab.index())
            .style(Style::default().fg(Color::DarkGray))
            .highlight_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );

        frame.render_widget(tabs, area);
    }

    /// Render the overview tab.
    fn render_overview(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Min(0),
        ])
        .split(area);

        // Welcome message
        let welcome = Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Welcome to ", Style::default().fg(Color::White)),
                Span::styled("TUI Core", Style::default().fg(Color::Cyan).bold()),
            ]),
            Line::from(Span::styled(
                "A modular TUI template built with Ratatui",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Overview ")
                .title_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(welcome, chunks[0]);

        // Progress gauge
        let gauge = Gauge::default()
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(" Progress ")
                    .title_style(Style::default().fg(Color::Yellow)),
            )
            .gauge_style(
                Style::default()
                    .fg(Color::Green)
                    .bg(Color::Black)
                    .add_modifier(Modifier::ITALIC),
            )
            .percent((self.progress * 100.0) as u16)
            .label(format!("{:.1}%", self.progress * 100.0));
        frame.render_widget(gauge, chunks[1]);

        // Sparkline
        let sparkline = Sparkline::default()
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(" Activity ")
                    .title_style(Style::default().fg(Color::Magenta)),
            )
            .data(&self.sparkline_data)
            .style(Style::default().fg(Color::Magenta));
        frame.render_widget(sparkline, chunks[2]);
    }

    /// Render the stats tab.
    fn render_stats(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

        // Multiple line gauges
        let gauges_data = [
            ("CPU", 0.45, Color::Green),
            ("Memory", 0.72, Color::Yellow),
            ("Disk", 0.33, Color::Blue),
        ];

        for (i, (label, value, color)) in gauges_data.iter().enumerate() {
            let gauge = LineGauge::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(format!(" {} ", label))
                        .title_style(Style::default().fg(*color)),
                )
                .filled_style(Style::default().fg(*color))
                .unfilled_style(Style::default().fg(Color::DarkGray))
                .ratio(*value)
                .line_set(symbols::line::THICK);
            frame.render_widget(gauge, chunks[i]);
        }

        // Info panel
        let info = Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Tick Count: ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    self.tick_count.to_string(),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(vec![
                Span::styled("Tab: ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{:?}", self.current_tab),
                    Style::default().fg(Color::Yellow),
                ),
            ]),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Info ")
                .title_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(info, chunks[3]);
    }

    /// Render the logs tab.
    fn render_logs(&mut self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .logs
            .iter()
            .map(|log| {
                let style = if log.contains("[ERROR]") {
                    Style::default().fg(Color::Red)
                } else if log.contains("[WARN]") {
                    Style::default().fg(Color::Yellow)
                } else if log.contains("[DEBUG]") {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default().fg(Color::Green)
                };
                ListItem::new(Line::from(Span::styled(log.clone(), style)))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(" Logs ")
                    .title_style(Style::default().fg(Color::Green)),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

        frame.render_stateful_widget(list, area, &mut self.log_state);
    }
}

impl Component for Dashboard {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        match key.code {
            KeyCode::Tab => {
                self.current_tab = self.current_tab.next();
                Ok(None)
            }
            KeyCode::BackTab => {
                self.current_tab = self.current_tab.prev();
                Ok(None)
            }
            KeyCode::Char('1') => {
                self.current_tab = DashboardTab::Overview;
                Ok(None)
            }
            KeyCode::Char('2') => {
                self.current_tab = DashboardTab::Stats;
                Ok(None)
            }
            KeyCode::Char('3') => {
                self.current_tab = DashboardTab::Logs;
                Ok(None)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.current_tab == DashboardTab::Logs {
                    let i = match self.log_state.selected() {
                        Some(i) => {
                            if i >= self.logs.len().saturating_sub(1) {
                                0
                            } else {
                                i + 1
                            }
                        }
                        None => 0,
                    };
                    self.log_state.select(Some(i));
                }
                Ok(None)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.current_tab == DashboardTab::Logs {
                    let i = match self.log_state.selected() {
                        Some(i) => {
                            if i == 0 {
                                self.logs.len().saturating_sub(1)
                            } else {
                                i - 1
                            }
                        }
                        None => 0,
                    };
                    self.log_state.select(Some(i));
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn on_tick(&mut self) -> Result<Option<Action>> {
        self.tick_count += 1;

        // Animate progress
        self.progress = (self.progress + 0.01) % 1.0;

        // Animate sparkline
        let last = *self.sparkline_data.last().unwrap_or(&5);
        let new_value = if self.tick_count % 2 == 0 {
            (last + 1).min(10)
        } else {
            last.saturating_sub(1)
        };
        self.sparkline_data.remove(0);
        self.sparkline_data.push(new_value);

        Ok(None)
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).split(area);

        // Render tabs
        self.render_tabs(frame, chunks[0]);

        // Render content based on current tab
        // Need to use a mutable reference for logs tab
        let mut dashboard = Dashboard {
            current_tab: self.current_tab,
            focused: self.focused,
            sparkline_data: self.sparkline_data.clone(),
            progress: self.progress,
            logs: self.logs.clone(),
            log_state: self.log_state.clone(),
            tick_count: self.tick_count,
        };

        match self.current_tab {
            DashboardTab::Overview => self.render_overview(frame, chunks[1]),
            DashboardTab::Stats => self.render_stats(frame, chunks[1]),
            DashboardTab::Logs => dashboard.render_logs(frame, chunks[1]),
        }
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn help_text(&self) -> Option<Vec<(&str, &str)>> {
        Some(vec![
            ("Tab", "Next tab"),
            ("Shift+Tab", "Previous tab"),
            ("1-3", "Jump to tab"),
            ("j/k", "Navigate logs"),
        ])
    }
}
