//! TUI Core - A modular TUI template built with Ratatui
//!
//! # Usage
//!
//! ```bash
//! # Run with default settings
//! cargo run
//!
//! # Run with debug mode
//! cargo run -- --debug
//!
//! # Run with mouse support
//! cargo run -- --mouse
//!
//! # Run with custom tick rate (ms)
//! cargo run -- --tick-rate 100
//!
//! # Show help
//! cargo run -- --help
//! ```

use clap::Parser;
use color_eyre::eyre::Result;
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use tui_core::config::{Args, Config};
use tui_core::App;

/// Initialize logging based on configuration.
fn init_logging(args: &Args) -> Result<()> {
    let log_level = if args.debug { "debug" } else { &args.log_level };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(log_level));

    if let Some(ref log_file) = args.log_file {
        // Log to file
        let file = std::fs::File::create(log_file)?;
        let file_layer = fmt::layer()
            .with_writer(file)
            .with_ansi(false);

        tracing_subscriber::registry()
            .with(filter)
            .with(file_layer)
            .init();
    } else if args.debug {
        // In debug mode without file, log to stderr (won't interfere with TUI)
        // But we'll skip it to keep terminal clean
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_writer(std::io::sink))
            .init();
    } else {
        // No logging in normal mode (TUI takes over terminal)
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_writer(std::io::sink))
            .init();
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // Install color-eyre panic and error hooks
    color_eyre::install()?;

    // Parse CLI arguments
    let args = Args::parse();

    // Initialize logging
    init_logging(&args)?;

    info!("TUI Core starting...");
    info!(?args, "Configuration");

    // Create config from args
    let config = Config::from_args(&args);

    // Create and run the application
    let mut app = App::new(config)?;
    app.run().await?;

    info!("TUI Core shutdown complete");
    Ok(())
}
