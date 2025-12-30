# AGENTS.md - Fractal Generator Implementation

## Project Overview
This reference implementation demonstrates a high-performance fractal generator (Mandelbrot, Julia, Burning Ship, Sierpinski) built with `tui-core`. It focuses on math rendering and real-time parameter tuning.

## Key Features
- **Fractal Canvas**: Main rendering area using high-resolution characters.
- **Control Panel**: Real-time adjustment of zoom, iterations, and colors.
- **Multiple Fractals**: Support for various fractal types.
- **Info Panel**: Performance stats and current coordinates.

## Setup Commands
- **Run**: `cargo run --release` (recommended for performance)
- **Build**: `cargo build --release`
- **Tests**: `cargo test`

## Architecture Specifics
- `FractalCanvas` (`src/components/fractal_canvas.rs`): Handles the pixel-to-terminal character mapping.
- `ControlPanel` (`src/components/control_panel.rs`): UI for adjusting parameters.
- `Fractals` (`src/fractals/`): Math implementations for each fractal type.

## Interaction Patterns
- **Arrow Keys**: Pan around the fractal.
- **+ / -**: Zoom in and out.
- **[ / ]**: Increase/Decrease max iterations.
- **Tab**: Switch between fractal types.
- **Space**: Cycle color palettes.
- **q**: Quit.

## Notes for AI Agents
- Heavy math calculations are done in the `render` pass; consider moving to background threads if performance degrades.
- Uses specialized characters for better "pixel" resolution in the terminal.
- The `release` profile is mandatory for smooth exploration.
- Check `src/fractals/mod.rs` to add new fractal equations.
