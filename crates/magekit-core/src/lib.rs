//! MageKit Core - Core types, configuration, and event system
//!
//! This crate provides the foundational types and utilities used across
//! all MageKit Explorer components.

pub mod config;
pub mod error;
pub mod event;
pub mod file_entry;
pub mod paths;

pub use config::Config;
pub use error::{Error, Result};
pub use file_entry::{FileEntry, SortDirection, SortKey, SortState, ViewMode};
