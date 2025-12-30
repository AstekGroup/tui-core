# AGENTS.md - TUI Core Framework Guide

## Project Overview
**TUI Core** is a modular, async-ready framework for building Terminal User Interfaces (TUI) in Rust using `ratatui` and `tokio`. It implements a component-based architecture inspired by modern frontend frameworks.

## Core Architecture
The framework is built around several key modules:
- **`App`** (`src/app.rs`): Orchestrates the application lifecycle, event loop, and component management.
- **`Tui`** (`src/tui.rs`): Handles terminal initialization, raw mode, and restoration.
- **`Event`** (`src/event.rs`): Async event handling (keyboard, mouse, tick) using `crossterm`.
- **`Action`** (`src/action.rs`): Internal command pattern for decoupling components.
- **`Component`** (`src/components/mod.rs`): Trait defining the lifecycle of UI elements (init, event handling, update, render).

## Setup Commands
- **Run project**: `cargo run`
- **Build**: `cargo build`
- **Run tests**: `cargo test`
- **Check code**: `cargo check`
- **Format code**: `cargo fmt`

## Key Patterns for AI Agents

### Creating a New Component
1. Implement the `Component` trait in `src/components/`.
2. Define its state and logic in `handle_key_event` and `render`.
3. Register the component in `Dashboard` (`src/components/dashboard.rs`) or `App`.

Example:
```rust
impl Component for MyComponent {
    fn render(&self, frame: &mut Frame, area: Rect) {
        frame.render_widget(Paragraph::new("Hello World"), area);
    }
}
```

### Handling Actions
Components can generate `Action`s to communicate with the rest of the application.
```rust
fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
    match key.code {
        KeyCode::Char('q') => Ok(Some(Action::Quit)),
        _ => Ok(None),
    }
}
```

## Project Structure
- `src/main.rs`: Entry point.
- `src/lib.rs`: Library exports.
- `src/app.rs`: Main application loop.
- `src/components/`: Directory for UI components.
  - `dashboard.rs`: Main view aggregator.
  - `status_bar.rs`: Bottom bar.
  - `help.rs`: Help modal.
- `implementation-examples/`: Working examples using this core.

## Best Practices
- **Async First**: Use `tokio` for I/O operations.
- **Decoupling**: Use `Action`s for cross-component communication.
- **Composition**: Prefer small, reusable components.
- **Error Handling**: Use `color_eyre::Result` everywhere.
- **Logging**: Use `tracing::info!` and `tracing::debug!`.

## Notes for AI Agents
- The event loop runs in `App::run`.
- All rendering happens in `App::render` which calls component `render` methods.
- Key bindings are handled by `Action::from_key_event` or directly in components.
- `?` opens the help modal by default.
- `Ctrl+C` or `q` (in some views) quits the app.
