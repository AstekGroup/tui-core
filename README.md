# TUI Core

<div align="center">

**A modular, asynchronous TUI framework template built with Rust, Ratatui, and Tokio**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

[Documentation](#documentation) • [Examples](#examples) • [Contributing](#contributing)

</div>

---

## Overview

**TUI Core** is a production-ready framework for building Terminal User Interfaces (TUI) in Rust. It provides a component-based architecture inspired by modern frontend frameworks, making it easy to create rich, interactive terminal applications.

### Key Features

- 🚀 **Async Event Handling**: Non-blocking input and tick events powered by Tokio
- 🧩 **Component-based Architecture**: Easy-to-extend UI elements with lifecycle management
- 🔄 **Action Pattern**: Decoupled communication between components
- 📦 **Ready-to-use Components**: Dashboard, Status Bar, Help Modal included
- 🎨 **Built on Ratatui**: Leverages the powerful Ratatui library for rendering
- 📚 **Implementation Examples**: Real-world applications demonstrating best practices

## Quick Start

### Prerequisites

- **Rust**: Latest stable version (1.70+)
- **Cargo**: Comes with Rust installation

### Installation

```bash
# Clone the repository
git clone https://github.com/AstekGroup/tui-core.git
cd tui-core

# Run the example application
cargo run
```

### Using as a Library

Add `tui-core` to your `Cargo.toml`:

```toml
[dependencies]
tui-core = { path = "../tui-core" }
# or from git:
# tui-core = { git = "https://github.com/AstekGroup/tui-core.git" }
```

Then use it in your application:

```rust
use tui_core::{App, Config};

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let config = Config::default();
    let mut app = App::new(config)?;
    app.run().await?;
    Ok(())
}
```

## Examples

This repository includes two complete implementation examples:

### 📁 File Explorer

A fully-featured terminal file explorer demonstrating:
- Directory navigation
- File preview
- Metadata display
- Breadcrumb navigation

```bash
cd implementation-examples/file-explorer
cargo run
```

See [File Explorer README](implementation-examples/file-explorer/README.md) for details.

### 🌀 Fractal Generator

A high-performance fractal explorer featuring:
- Multiple fractal types (Mandelbrot, Julia, Burning Ship, Sierpinski)
- Real-time panning and zooming
- Iteration and color adjustments
- High-resolution terminal rendering

```bash
cd implementation-examples/fractal-generator
cargo run --release  # Release mode recommended for performance
```

See [Fractal Generator README](implementation-examples/fractal-generator/README.md) for details.

## Architecture

TUI Core follows a component-based architecture:

```
┌─────────────────────────────────────────┐
│              Application                │
│  ┌───────────────────────────────────┐ │
│  │         Event Handler             │ │
│  │  (Keyboard, Mouse, Tick, Resize) │ │
│  └──────────────┬────────────────────┘ │
│                 │                      │
│  ┌──────────────▼────────────────────┐ │
│  │         Component System          │ │
│  │  ┌──────────┐  ┌──────────────┐  │ │
│  │  │ Dashboard│  │ Status Bar   │  │ │
│  │  └──────────┘  └──────────────┘  │ │
│  │  ┌──────────┐  ┌──────────────┐  │ │
│  │  │   Help   │  │  Your Custom │  │ │
│  │  │   Popup  │  │  Components   │  │ │
│  │  └──────────┘  └──────────────┘  │ │
│  └────────────────────────────────────┘ │
│                 │                      │
│  ┌──────────────▼────────────────────┐ │
│  │         Action System            │ │
│  │  (Decoupled Communication)      │ │
│  └──────────────────────────────────┘ │
└─────────────────────────────────────────┘
```

### Core Modules

- **`App`**: Application lifecycle and event loop orchestration
- **`Tui`**: Terminal initialization, raw mode, and restoration
- **`Event`**: Async event handling (keyboard, mouse, tick)
- **`Action`**: Internal command pattern for component communication
- **`Component`**: Trait defining UI element lifecycle

## Documentation

- **[AGENTS.md](AGENTS.md)**: Guide for AI coding assistants
- **[DEVPLAN.md](DEVPLAN.md)**: Development roadmap and progress
- **[docs/](docs/)**: Technical documentation and Architecture Decision Records (ADRs)
- **[API Documentation](https://docs.rs/tui-core)**: Coming soon

## Project Structure

```
tui-core/
├── src/                    # Core framework source
│   ├── app.rs             # Application lifecycle
│   ├── tui.rs             # Terminal management
│   ├── event.rs            # Event handling
│   ├── action.rs           # Action system
│   └── components/         # Built-in components
├── implementation-examples/ # Example applications
│   ├── file-explorer/      # File browser example
│   └── fractal-generator/  # Fractal renderer example
├── docs/                   # Documentation
│   ├── adr/               # Architecture Decision Records
│   └── technical/         # Technical guides
├── AGENTS.md              # AI assistant guide
├── DEVPLAN.md             # Development plan
└── README.md              # This file
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint code
cargo clippy

# Check without building
cargo check
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Development Guidelines

- Follow Rust conventions and best practices
- Add tests for new features
- Update documentation as needed
- Ensure all tests pass before submitting

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Ratatui](https://github.com/ratatui-org/ratatui) - A Rust library for building rich terminal user interfaces
- Powered by [Tokio](https://tokio.rs/) - An async runtime for Rust
- Event handling via [Crossterm](https://github.com/crossterm-rs/crossterm) - Cross-platform terminal manipulation

## Support

For questions, issues, or contributions:
- 📧 Open an [Issue](https://github.com/AstekGroup/tui-core/issues)
- 💬 Start a [Discussion](https://github.com/AstekGroup/tui-core/discussions)
- 📖 Check the [Documentation](docs/)

---

<div align="center">

Made with ❤️ by [AstekGroup](https://github.com/AstekGroup)

</div>
