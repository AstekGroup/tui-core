# AGENTS.md - File Explorer Implementation

## Project Overview
This is a reference implementation of a file explorer using the `tui-core` framework. It features a file tree, preview panel, and breadcrumb navigation.

## Key Features
- **File Tree**: Navigate directories with arrow keys.
- **File Preview**: Instant preview of text files.
- **File Info**: Detailed metadata for the selected item.
- **Breadcrumb**: Path navigation bar.

## Setup Commands
- **Run**: `cargo run` (from `implementation-examples/file-explorer/`)
- **Build**: `cargo build`
- **Tests**: `cargo test`

## Architecture Specifics
This implementation uses the `tui-core` component model:
- `App` (`src/app.rs`): Specialized for file navigation.
- `FileTree` (`src/components/file_tree.rs`): Handles FS traversal and selection state.
- `FilePreview` (`src/components/file_preview.rs`): Logic for reading and displaying file content.
- `FileInfo` (`src/components/file_info.rs`): Extracts file metadata (size, permissions, dates).

## Interaction Patterns
- **Arrow Keys**: Navigate the tree.
- **Enter**: Enter directory or open file.
- **Backspace**: Go up one directory.
- **q / Esc**: Quit.

## Notes for AI Agents
- The FS operations are performed using `std::fs`.
- Large file previews are truncated to avoid UI lag.
- Current selection state is shared between components via the `App` state or actions.
- Check `src/components/mod.rs` for the main layout composition.
