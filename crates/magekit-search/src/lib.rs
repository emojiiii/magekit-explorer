//! MageKit Search - Search engine
//!
//! This crate provides search functionality including:
//! - File name filtering for current directory
//! - ripgrep integration for content search (streaming)
//! - Tantivy indexing for fast repeated queries
//! - Index service with file system watcher integration
//!
//! ## Filter Syntax
//!
//! The filter supports special syntax:
//! - `type:dir` - Only directories
//! - `type:image` - Image files
//! - `type:code` - Code files
//! - `path:pattern` - Filter by path pattern
//! - Plain text - Filter by file name

mod filter;
mod indexer;
mod ripgrep;
mod service;

pub use filter::*;
pub use indexer::*;
pub use ripgrep::*;
pub use service::*;
