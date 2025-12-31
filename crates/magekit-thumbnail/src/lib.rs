//! MageKit Thumbnail - Thumbnail generation and caching
//!
//! This crate provides high-performance thumbnail generation with:
//! - Rust-native image processing for common formats
//! - macOS QuickLook integration for videos/PDFs/documents
//! - Two-tier caching (memory LRU + disk)
//! - Icon service for file type and application icons

pub mod cache;
pub mod generator;
pub mod icon;
pub mod service;

pub use generator::{ImageGenerator, ThumbnailGenerator};
pub use icon::{icon_url_for_path, parse_icon_url, IconData, IconFormat, IconService, IconType, SystemIcon};
pub use service::{ThumbnailService, ThumbnailSize};

#[cfg(target_os = "macos")]
pub mod quicklook;
