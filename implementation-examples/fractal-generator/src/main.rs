//! Fractal Generator - A TUI fractal explorer built with tui-core
//!
//! # Usage
//!
//! ```bash
//! # Run the fractal generator
//! cargo run --release
//!
//! # Show help
//! cargo run -- --help
//! ```
//!
//! # Controls
//!
//! - `1-4`: Switch between fractal types
//! - `Tab`: Switch between canvas and controls
//! - Arrow keys / `hjkl`: Pan view (canvas) or navigate (controls)
//! - `+/-`: Zoom in/out
//! - `r`: Reset view
//! - `?`: Show help
//! - `q`: Quit

use clap::Parser;
use color_eyre::eyre::Result;
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod app;
mod components;
mod fractals;

use app::FractalApp;

/// CLI arguments
#[derive(Parser, Debug)]
#[command(
    name = "fractal-generator",
    author,
    version,
    about = "A TUI fractal generator built with tui-core"
)]
struct Args {
    /// Enable debug logging to file
    #[arg(short, long)]
    debug: bool,

    /// Log file path
    #[arg(long, value_name = "FILE", default_value = "fractal.log")]
    log_file: std::path::PathBuf,
}

/// Initialize logging
fn init_logging(args: &Args) -> Result<()> {
    if args.debug {
        let file = std::fs::File::create(&args.log_file)?;
        let file_layer = fmt::layer()
            .with_writer(file)
            .with_ansi(false);

        tracing_subscriber::registry()
            .with(EnvFilter::new("debug"))
            .with(file_layer)
            .init();
    } else {
        tracing_subscriber::registry()
            .with(EnvFilter::new("error"))
            .with(fmt::layer().with_writer(std::io::sink))
            .init();
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Args::parse();
    init_logging(&args)?;

    info!("Fractal Generator starting...");

    let mut app = FractalApp::new()?;
    app.run().await?;

    info!("Fractal Generator shutdown complete");
    Ok(())
}
