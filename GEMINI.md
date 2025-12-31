# MageKit Explorer

## Project Overview
MageKit Explorer is a modern, high-performance file manager built for macOS using **Rust** and **GPUI**. It is designed for power users with a focus on keyboard efficiency, speed, and extensibility.

**Key Features:**
*   **Fast:** Virtualized lists and non-blocking UI.
*   **Keyboard-Centric:** Command palette and consistent shortcuts.
*   **Efficient Thumbnails:** Hybrid Rust-native and macOS QuickLook generation.
*   **Powerful Search:** Streaming search (ripgrep) and indexed search (Tantivy).
*   **Extensible:** Planned plugin system.

## Workspace Structure
The project is organized as a Cargo workspace with the following crates:

*   **`crates/magekit-app`**: The main application shell and UI implementation using GPUI.
*   **`crates/magekit-core`**: Core data types, configuration, and event bus.
*   **`crates/magekit-fs`**: File system operations, listing, and watching.
*   **`crates/magekit-thumbnail`**: Thumbnail generation (memory/disk cache, QuickLook integration).
*   **`crates/magekit-search`**: Search engine services (ripgrep integration, Tantivy indexing).
*   **`crates/magekit-plugins`**: Plugin system infrastructure (manifest parsing, registry).

## Development

### Prerequisites
*   Rust 1.75+
*   macOS (Required for GPUI and system integrations)
*   Xcode Command Line Tools

### Build & Run
Run the application from the root directory:

```bash
# Check compilation
cargo check

# Build release binary
cargo build --release

# Run the application
cargo run --package magekit-app
```

### Testing
Run the test suite:

```bash
# Run all tests
cargo test

# Run specific crate tests
cargo test --package magekit-core
```

### Code Style & Conventions
*   **Non-Blocking UI:** The UI thread (`magekit-app`) must never block on I/O. All file operations, thumbnail generation, and search queries must be offloaded to background tasks via channels or `spawn`.
*   **Error Handling:** Use `thiserror` for library errors and `anyhow` for application-level error handling.
*   **Logging:** Structured logging is implemented via `tracing`. Logs are written to `~/.magekit/logs/` and stdout.
*   **Architecture:** Follows a strict separation of concerns. `magekit-app` depends on other crates, but core crates (fs, thumbnail, search) remain independent of the UI.

## Documentation References
*   `docs/ARCHITECTURE.md`: detailed system design and component interaction.
*   `docs/DEV_PLAN.md`: Current roadmap and milestone status.
*   `docs/PRODUCT.md`: Product requirements and feature specs.
