//! MageKit FS - File system operations
//!
//! This crate provides file system operations including:
//! - Directory listing
//! - File watching
//! - File operations (copy, move, delete, etc.)
//! - Opening files with default applications

pub mod listing;
pub mod opener;
pub mod operations;
pub mod watcher;

pub use listing::DirectoryListing;
pub use opener::open_with_default_app;
#[cfg(target_os = "macos")]
pub use opener::reveal_in_finder;
pub use operations::{
    ConflictResolution, FileOperation, OperationQueue, OperationState, OperationStatus,
};
pub use watcher::FileWatcher;
