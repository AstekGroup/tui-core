//! Component system module.
//!
//! Provides the Component trait and built-in components.
//! Components are reusable UI elements that encapsulate their own
//! state, event handling, and rendering logic.

mod dashboard;
mod help;
pub mod status_bar;

pub use dashboard::Dashboard;
pub use help::HelpPopup;
pub use status_bar::{AppMode, StatusBar};

use crossterm::event::{KeyEvent, MouseEvent};
use ratatui::prelude::*;

use crate::action::Action;
use crate::event::Event;
use crate::Result;

/// Trait for UI components.
///
/// Components are self-contained UI elements that handle their own:
/// - State management
/// - Event handling
/// - Rendering
///
/// # Example
///
/// ```rust,ignore
/// struct MyComponent {
///     counter: i32,
/// }
///
/// impl Component for MyComponent {
///     fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
///         match key.code {
///             KeyCode::Up => self.counter += 1,
///             KeyCode::Down => self.counter -= 1,
///             _ => {}
///         }
///         Ok(None)
///     }
///
///     fn render(&self, frame: &mut Frame, area: Rect) {
///         let text = format!("Counter: {}", self.counter);
///         frame.render_widget(Paragraph::new(text), area);
///     }
/// }
/// ```
pub trait Component {
    /// Initialize the component.
    ///
    /// Called once when the component is created.
    fn init(&mut self) -> Result<()> {
        Ok(())
    }

    /// Handle an incoming event.
    ///
    /// This is the main event dispatcher that routes to specific handlers.
    /// Override this for custom event handling logic.
    fn handle_event(&mut self, event: &Event) -> Result<Option<Action>> {
        match event {
            Event::Key(key) => self.handle_key_event(*key),
            Event::Mouse(mouse) => self.handle_mouse_event(*mouse),
            Event::Tick => self.on_tick(),
            Event::Resize(w, h) => self.on_resize(*w, *h),
            Event::FocusGained => {
                self.on_focus(true);
                Ok(None)
            }
            Event::FocusLost => {
                self.on_focus(false);
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    /// Handle keyboard events.
    ///
    /// Override this to handle keyboard input.
    fn handle_key_event(&mut self, _key: KeyEvent) -> Result<Option<Action>> {
        Ok(None)
    }

    /// Handle mouse events.
    ///
    /// Override this to handle mouse input.
    fn handle_mouse_event(&mut self, _mouse: MouseEvent) -> Result<Option<Action>> {
        Ok(None)
    }

    /// Update component state based on an action.
    ///
    /// Called after an action is generated, allowing components
    /// to react to actions and potentially generate new ones.
    fn update(&mut self, _action: &Action) -> Result<Option<Action>> {
        Ok(None)
    }

    /// Render the component.
    ///
    /// This is called every frame. Components should render
    /// themselves into the provided area.
    fn render(&self, frame: &mut Frame, area: Rect);

    /// Called on each tick event.
    ///
    /// Useful for animations or periodic updates.
    fn on_tick(&mut self) -> Result<Option<Action>> {
        Ok(None)
    }

    /// Called when the terminal is resized.
    fn on_resize(&mut self, _width: u16, _height: u16) -> Result<Option<Action>> {
        Ok(None)
    }

    /// Called when focus state changes.
    fn on_focus(&mut self, _focused: bool) {}

    /// Check if the component is focused.
    fn is_focused(&self) -> bool {
        false
    }

    /// Set the focus state of the component.
    fn set_focused(&mut self, _focused: bool) {}

    /// Get a description of the component for help text.
    fn help_text(&self) -> Option<Vec<(&str, &str)>> {
        None
    }
}

/// A boxed component for dynamic dispatch.
pub type BoxedComponent = Box<dyn Component + Send>;

/// Focus direction for navigation between components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusDirection {
    Next,
    Previous,
    Up,
    Down,
    Left,
    Right,
}
