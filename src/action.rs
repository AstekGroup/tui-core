//! Application actions module.
//!
//! Defines all possible actions that can be triggered in the application.
//! Actions provide a clean separation between event handling and state updates.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Application-level actions.
///
/// Actions represent commands that modify application state or trigger behaviors.
/// They provide a layer of abstraction between raw events and business logic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    // ========== Application Lifecycle ==========
    /// Quit the application
    Quit,
    /// Suspend the TUI (e.g., for shell access)
    Suspend,
    /// Resume the TUI after suspension
    Resume,
    /// Clear the screen
    ClearScreen,

    // ========== Rendering ==========
    /// Trigger a render
    Render,
    /// Tick event (for animations/timers)
    Tick,
    /// Terminal was resized
    Resize(u16, u16),

    // ========== Navigation ==========
    /// Move up
    Up,
    /// Move down
    Down,
    /// Move left
    Left,
    /// Move right
    Right,
    /// Go to first item
    First,
    /// Go to last item
    Last,
    /// Page up
    PageUp,
    /// Page down
    PageDown,
    /// Next tab/section
    NextTab,
    /// Previous tab/section
    PrevTab,
    /// Select/confirm current item
    Select,
    /// Go back/cancel
    Back,

    // ========== Editing ==========
    /// Enter edit mode
    EnterEditMode,
    /// Exit edit mode
    ExitEditMode,
    /// Submit current input
    Submit,
    /// Delete character
    Delete,
    /// Backspace
    Backspace,
    /// Insert character
    InsertChar(char),

    // ========== UI State ==========
    /// Toggle help panel
    ToggleHelp,
    /// Toggle debug mode
    ToggleDebug,
    /// Show a notification
    Notify(String),
    /// Clear notifications
    ClearNotify,

    // ========== Focus Management ==========
    /// Focus next component
    FocusNext,
    /// Focus previous component
    FocusPrev,
    /// Focus gained by terminal
    FocusGained,
    /// Focus lost by terminal
    FocusLost,

    // ========== Custom ==========
    /// No operation (useful as default)
    Noop,
    /// Custom action with string payload
    Custom(String),
}

impl Action {
    /// Convert a key event to an action using default key bindings.
    ///
    /// This provides sensible defaults that can be overridden by custom key maps.
    pub fn from_key_event(key: KeyEvent) -> Self {
        match (key.modifiers, key.code) {
            // Quit actions
            (KeyModifiers::CONTROL, KeyCode::Char('c')) => Action::Quit,
            (KeyModifiers::CONTROL, KeyCode::Char('q')) => Action::Quit,
            (KeyModifiers::NONE, KeyCode::Char('q')) => Action::Quit,
            (KeyModifiers::NONE, KeyCode::Esc) => Action::Back,

            // Suspend
            (KeyModifiers::CONTROL, KeyCode::Char('z')) => Action::Suspend,

            // Navigation
            (KeyModifiers::NONE, KeyCode::Up) => Action::Up,
            (KeyModifiers::NONE, KeyCode::Down) => Action::Down,
            (KeyModifiers::NONE, KeyCode::Left) => Action::Left,
            (KeyModifiers::NONE, KeyCode::Right) => Action::Right,
            (KeyModifiers::NONE, KeyCode::Char('k')) => Action::Up,
            (KeyModifiers::NONE, KeyCode::Char('j')) => Action::Down,
            (KeyModifiers::NONE, KeyCode::Char('h')) => Action::Left,
            (KeyModifiers::NONE, KeyCode::Char('l')) => Action::Right,
            (KeyModifiers::NONE, KeyCode::Home) => Action::First,
            (KeyModifiers::NONE, KeyCode::End) => Action::Last,
            (KeyModifiers::NONE, KeyCode::Char('g')) => Action::First,
            (KeyModifiers::SHIFT, KeyCode::Char('G')) => Action::Last,
            (KeyModifiers::NONE, KeyCode::PageUp) => Action::PageUp,
            (KeyModifiers::NONE, KeyCode::PageDown) => Action::PageDown,
            (KeyModifiers::CONTROL, KeyCode::Char('u')) => Action::PageUp,
            (KeyModifiers::CONTROL, KeyCode::Char('d')) => Action::PageDown,

            // Tabs
            (KeyModifiers::NONE, KeyCode::Tab) => Action::NextTab,
            (KeyModifiers::SHIFT, KeyCode::BackTab) => Action::PrevTab,

            // Selection
            (KeyModifiers::NONE, KeyCode::Enter) => Action::Select,
            (KeyModifiers::NONE, KeyCode::Char(' ')) => Action::Select,

            // UI toggles
            (KeyModifiers::NONE, KeyCode::Char('?')) => Action::ToggleHelp,
            (KeyModifiers::ALT, KeyCode::Char('d')) => Action::ToggleDebug,

            // Focus
            (KeyModifiers::CONTROL, KeyCode::Char('n')) => Action::FocusNext,
            (KeyModifiers::CONTROL, KeyCode::Char('p')) => Action::FocusPrev,

            // Editing
            (KeyModifiers::NONE, KeyCode::Backspace) => Action::Backspace,
            (KeyModifiers::NONE, KeyCode::Delete) => Action::Delete,
            (KeyModifiers::NONE, KeyCode::Char(c)) => Action::InsertChar(c),
            (KeyModifiers::SHIFT, KeyCode::Char(c)) => Action::InsertChar(c),

            // Default
            _ => Action::Noop,
        }
    }

    /// Check if this action should trigger a quit.
    pub fn is_quit(&self) -> bool {
        matches!(self, Action::Quit)
    }

    /// Check if this action is a navigation action.
    pub fn is_navigation(&self) -> bool {
        matches!(
            self,
            Action::Up
                | Action::Down
                | Action::Left
                | Action::Right
                | Action::First
                | Action::Last
                | Action::PageUp
                | Action::PageDown
                | Action::NextTab
                | Action::PrevTab
        )
    }

    /// Check if this action is an editing action.
    pub fn is_editing(&self) -> bool {
        matches!(
            self,
            Action::InsertChar(_)
                | Action::Backspace
                | Action::Delete
                | Action::Submit
                | Action::EnterEditMode
                | Action::ExitEditMode
        )
    }
}

impl Default for Action {
    fn default() -> Self {
        Action::Noop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quit_detection() {
        assert!(Action::Quit.is_quit());
        assert!(!Action::Up.is_quit());
    }

    #[test]
    fn test_navigation_detection() {
        assert!(Action::Up.is_navigation());
        assert!(Action::Down.is_navigation());
        assert!(Action::PageUp.is_navigation());
        assert!(!Action::Quit.is_navigation());
    }

    #[test]
    fn test_from_key_event() {
        let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        assert_eq!(Action::from_key_event(key), Action::Quit);

        let key = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(Action::from_key_event(key), Action::Up);
    }
}
