//! File Explorer - A TUI file explorer built with tui-core
//!
//! # Usage
//!
//! ```bash
//! # Run in current directory
//! cargo run
//!
//! # Run in specific directory
//! cargo run -- /path/to/directory
//!
//! # Show help
//! cargo run -- --help
//! ```

use std::path::PathBuf;

use clap::Parser;
use color_eyre::eyre::Result;
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod app;
mod components;

use app::FileExplorerApp;

/// CLI arguments
#[derive(Parser, Debug)]
#[command(
    name = "file-explorer",
    author,
    version,
    about = "A TUI file explorer built with tui-core"
)]
struct Args {
    /// Starting directory (defaults to current directory)
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,

    /// Enable debug logging to file
    #[arg(short, long)]
    debug: bool,

    /// Log file path
    #[arg(long, value_name = "FILE", default_value = "file-explorer.log")]
    log_file: PathBuf,
}

/// Initialize logging.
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
        // No logging in normal mode
        tracing_subscriber::registry()
            .with(EnvFilter::new("error"))
            .with(fmt::layer().with_writer(std::io::sink))
            .init();
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // Install panic handler
    color_eyre::install()?;

    // Parse CLI args
    let args = Args::parse();

    // Initialize logging
    init_logging(&args)?;

    info!("File Explorer starting...");
    info!(?args, "Configuration");

    // Validate path if provided
    let start_path = if let Some(ref path) = args.path {
        if !path.exists() {
            eprintln!("Error: Path does not exist: {}", path.display());
            std::process::exit(1);
        }
        if !path.is_dir() {
            eprintln!("Error: Path is not a directory: {}", path.display());
            std::process::exit(1);
        }
        Some(path.canonicalize()?)
    } else {
        None
    };

    // Create and run app
    let mut app = FileExplorerApp::new(start_path)?;
    app.run().await?;

    info!("File Explorer shutdown complete");
    Ok(())
}
