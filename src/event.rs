//! Async event handling module.
//!
//! Provides an async event handler using tokio and crossterm's event-stream feature.
//! Supports keyboard, mouse, resize events, and periodic ticks.

use std::time::Duration;

use crossterm::event::{
    Event as CrosstermEvent, EventStream, KeyEvent, KeyEventKind, MouseEvent,
};
use futures::{FutureExt, StreamExt};
use tokio::sync::mpsc;

/// Application events.
#[derive(Debug, Clone)]
pub enum Event {
    /// Terminal tick event (for animations/updates)
    Tick,
    /// Render event (signals UI should redraw)
    Render,
    /// Keyboard event
    Key(KeyEvent),
    /// Mouse event
    Mouse(MouseEvent),
    /// Terminal resize event
    Resize(u16, u16),
    /// Focus gained
    FocusGained,
    /// Focus lost
    FocusLost,
    /// Paste event (if supported)
    Paste(String),
    /// Error event
    Error(String),
}

/// Configuration for the event handler.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EventConfig {
    /// Tick rate in milliseconds
    pub tick_rate: u64,
    /// Render rate in milliseconds
    pub render_rate: u64,
}

impl Default for EventConfig {
    fn default() -> Self {
        Self {
            tick_rate: 250,
            render_rate: 16, // ~60 FPS
        }
    }
}

/// Async event handler.
///
/// Spawns a background task that polls for terminal events
/// and sends them through an mpsc channel.
pub struct EventHandler {
    /// Event receiver
    rx: mpsc::UnboundedReceiver<Event>,
    /// Task handle for cleanup
    #[allow(dead_code)]
    task: tokio::task::JoinHandle<()>,
}

impl EventHandler {
    /// Create a new event handler with default configuration.
    pub fn new() -> Self {
        Self::with_config(EventConfig::default())
    }

    /// Create a new event handler with custom configuration.
    pub fn with_config(config: EventConfig) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(Self::event_loop(tx, config));
        Self { rx, task }
    }

    /// The main event loop that runs in a background task.
    async fn event_loop(tx: mpsc::UnboundedSender<Event>, config: EventConfig) {
        let mut reader = EventStream::new();
        let mut tick_interval = tokio::time::interval(Duration::from_millis(config.tick_rate));
        let mut render_interval = tokio::time::interval(Duration::from_millis(config.render_rate));

        // Prevent intervals from catching up if we fall behind
        tick_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        render_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            let event = tokio::select! {
                _ = tick_interval.tick() => Some(Event::Tick),
                _ = render_interval.tick() => Some(Event::Render),
                event = reader.next().fuse() => {
                    match event {
                        Some(Ok(event)) => Self::convert_event(event),
                        Some(Err(e)) => Some(Event::Error(e.to_string())),
                        None => None,
                    }
                }
            };

            if let Some(event) = event {
                if tx.send(event).is_err() {
                    // Receiver dropped, exit the loop
                    break;
                }
            }
        }
    }

    /// Convert crossterm events to our Event type.
    fn convert_event(event: CrosstermEvent) -> Option<Event> {
        match event {
            CrosstermEvent::Key(key) => {
                // On Windows, filter out key release events
                if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                    Some(Event::Key(key))
                } else {
                    None
                }
            }
            CrosstermEvent::Mouse(mouse) => Some(Event::Mouse(mouse)),
            CrosstermEvent::Resize(w, h) => Some(Event::Resize(w, h)),
            CrosstermEvent::FocusGained => Some(Event::FocusGained),
            CrosstermEvent::FocusLost => Some(Event::FocusLost),
            CrosstermEvent::Paste(s) => Some(Event::Paste(s)),
        }
    }

    /// Receive the next event.
    ///
    /// Returns `None` if the event handler has been shut down.
    pub async fn next(&mut self) -> Option<Event> {
        self.rx.recv().await
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_config_default() {
        let config = EventConfig::default();
        assert_eq!(config.tick_rate, 250);
        assert_eq!(config.render_rate, 16);
    }
}
