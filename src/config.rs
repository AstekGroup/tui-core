//! Configuration module.
//!
//! Handles application configuration, including CLI arguments and file-based config.

use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::event::EventConfig;

/// CLI arguments.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Configuration file path
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Enable debug mode
    #[arg(short, long)]
    pub debug: bool,

    /// Tick rate in milliseconds
    #[arg(long, default_value = "250")]
    pub tick_rate: u64,

    /// Render rate in milliseconds (lower = smoother but more CPU)
    #[arg(long, default_value = "16")]
    pub render_rate: u64,

    /// Enable mouse support
    #[arg(long)]
    pub mouse: bool,

    /// Log file path
    #[arg(long, value_name = "FILE")]
    pub log_file: Option<PathBuf>,

    /// Log level (trace, debug, info, warn, error)
    #[arg(long, default_value = "info")]
    pub log_level: String,
}

/// Application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Event handling configuration
    #[serde(default)]
    pub events: EventConfig,

    /// Enable mouse support
    #[serde(default)]
    pub mouse_enabled: bool,

    /// Debug mode
    #[serde(default)]
    pub debug: bool,

    /// UI configuration
    #[serde(default)]
    pub ui: UiConfig,

    /// Keybindings
    #[serde(default)]
    pub keybindings: KeyBindings,
}

/// UI configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Show status bar
    #[serde(default = "default_true")]
    pub show_status_bar: bool,

    /// Show clock in status bar
    #[serde(default = "default_true")]
    pub show_clock: bool,

    /// Border style (single, double, rounded, thick)
    #[serde(default = "default_border_style")]
    pub border_style: String,

    /// Color scheme (default, dark, light)
    #[serde(default = "default_color_scheme")]
    pub color_scheme: String,
}

fn default_true() -> bool {
    true
}

fn default_border_style() -> String {
    "rounded".into()
}

fn default_color_scheme() -> String {
    "default".into()
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            show_status_bar: true,
            show_clock: true,
            border_style: "rounded".into(),
            color_scheme: "default".into(),
        }
    }
}

/// Keybindings configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KeyBindings {
    /// Quit key
    #[serde(default = "default_quit_key")]
    pub quit: String,

    /// Help key
    #[serde(default = "default_help_key")]
    pub help: String,
}

fn default_quit_key() -> String {
    "q".into()
}

fn default_help_key() -> String {
    "?".into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            events: EventConfig::default(),
            mouse_enabled: false,
            debug: false,
            ui: UiConfig::default(),
            keybindings: KeyBindings::default(),
        }
    }
}

impl Config {
    /// Create configuration from CLI arguments.
    pub fn from_args(args: &Args) -> Self {
        let mut config = if let Some(ref path) = args.config {
            Self::load_from_file(path).unwrap_or_default()
        } else {
            Self::default()
        };

        // Override with CLI args
        config.events.tick_rate = args.tick_rate;
        config.events.render_rate = args.render_rate;
        config.mouse_enabled = args.mouse;
        config.debug = args.debug;

        config
    }

    /// Load configuration from a file.
    pub fn load_from_file(path: &PathBuf) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// Save configuration to a file.
    pub fn save_to_file(&self, path: &PathBuf) -> crate::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Get event configuration.
    pub fn event_config(&self) -> EventConfig {
        self.events.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(!config.debug);
        assert!(!config.mouse_enabled);
        assert!(config.ui.show_status_bar);
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let parsed: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(config.debug, parsed.debug);
    }
}
