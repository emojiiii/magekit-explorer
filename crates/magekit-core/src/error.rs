//! Error types for MageKit Explorer

use std::path::PathBuf;
use thiserror::Error;

/// Result type alias using MageKit's Error type
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for MageKit Explorer
#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File not found: {path}")]
    FileNotFound { path: PathBuf },

    #[error("Permission denied: {path}")]
    PermissionDenied { path: PathBuf },

    #[error("Invalid path: {path}")]
    InvalidPath { path: PathBuf },

    #[error("Operation cancelled")]
    Cancelled,

    #[error("Config error: {0}")]
    Config(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Thumbnail generation failed: {0}")]
    Thumbnail(String),

    #[error("Search error: {0}")]
    Search(String),

    #[error("Plugin error: {0}")]
    Plugin(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Watch error: {0}")]
    Watch(String),
}

impl Error {
    /// Check if this error is recoverable
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Error::FileNotFound { .. }
                | Error::PermissionDenied { .. }
                | Error::Cancelled
                | Error::Thumbnail(_)
        )
    }
}
