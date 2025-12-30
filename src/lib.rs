//! # TUI Core
//!
//! A modular TUI (Terminal User Interface) template built with Ratatui.
//!
//! ## Architecture
//!
//! This template follows a component-based architecture with async event handling:
//!
//! - **App**: Application state and lifecycle management
//! - **Tui**: Terminal initialization and restoration
//! - **Event**: Async event handling with crossterm
//! - **Action**: Application-level actions/commands
//! - **Components**: Reusable UI components with the Component trait
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use tui_core::{App, Tui, Event};
//!
//! #[tokio::main]
//! async fn main() -> color_eyre::Result<()> {
//!     color_eyre::install()?;
//!     let mut app = App::new()?;
//!     app.run().await?;
//!     Ok(())
//! }
//! ```

pub mod action;
pub mod app;
pub mod components;
pub mod config;
pub mod event;
pub mod tui;

// Re-exports for convenience
pub use action::Action;
pub use app::App;
pub use components::Component;
pub use config::Config;
pub use event::{Event, EventHandler};
pub use tui::Tui;

/// Application result type using color_eyre
pub type Result<T> = color_eyre::Result<T>;
