//! File entry types representing files and directories

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

/// Represents a file or directory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// Full path to the file
    pub path: PathBuf,
    /// File name (last component of path)
    pub name: String,
    /// File extension (if any)
    pub extension: Option<String>,
    /// Whether this is a directory
    pub is_dir: bool,
    /// Whether this is a symlink
    pub is_symlink: bool,
    /// File size in bytes (0 for directories)
    pub size: u64,
    /// Last modification time
    pub modified: Option<SystemTime>,
    /// Creation time
    pub created: Option<SystemTime>,
    /// Whether the file is hidden (starts with '.' on Unix)
    pub is_hidden: bool,
    /// Whether the file is read-only
    pub is_readonly: bool,
}

impl FileEntry {
    /// Create a new FileEntry from a path and metadata
    pub fn from_path(path: PathBuf, metadata: &std::fs::Metadata) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let extension = if metadata.is_file() {
            path.extension().map(|e| e.to_string_lossy().to_string())
        } else {
            None
        };

        let is_hidden = name.starts_with('.');

        Self {
            path,
            name,
            extension,
            is_dir: metadata.is_dir(),
            is_symlink: metadata.is_symlink(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
            created: metadata.created().ok(),
            is_hidden,
            is_readonly: metadata.permissions().readonly(),
        }
    }

    /// Get the file type as a string for display
    pub fn file_type(&self) -> &str {
        if self.is_dir {
            "Folder"
        } else if let Some(ext) = &self.extension {
            ext.as_str()
        } else {
            "File"
        }
    }

    /// Get human-readable file size
    pub fn human_size(&self) -> String {
        if self.is_dir {
            return "--".to_string();
        }

        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if self.size >= GB {
            format!("{:.1} GB", self.size as f64 / GB as f64)
        } else if self.size >= MB {
            format!("{:.1} MB", self.size as f64 / MB as f64)
        } else if self.size >= KB {
            format!("{:.1} KB", self.size as f64 / KB as f64)
        } else {
            format!("{} B", self.size)
        }
    }
}

/// Sort key for file entries
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortKey {
    Name,
    Size,
    Modified,
    Type,
}

/// Sort direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    pub fn toggle(&self) -> Self {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

/// Sort state combining key and direction
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SortState {
    pub key: SortKey,
    pub direction: SortDirection,
    /// Whether to show directories first
    pub dirs_first: bool,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            key: SortKey::Name,
            direction: SortDirection::Ascending,
            dirs_first: true,
        }
    }
}

impl SortState {
    /// Compare two file entries according to current sort state
    pub fn compare(&self, a: &FileEntry, b: &FileEntry) -> std::cmp::Ordering {
        use std::cmp::Ordering;

        // Directories first if enabled
        if self.dirs_first {
            match (a.is_dir, b.is_dir) {
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                _ => {}
            }
        }

        let ordering = match self.key {
            SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortKey::Size => a.size.cmp(&b.size),
            SortKey::Modified => a.modified.cmp(&b.modified),
            SortKey::Type => {
                let a_type = a.extension.as_deref().unwrap_or("");
                let b_type = b.extension.as_deref().unwrap_or("");
                a_type.cmp(b_type)
            }
        };

        match self.direction {
            SortDirection::Ascending => ordering,
            SortDirection::Descending => ordering.reverse(),
        }
    }
}

/// View mode for file display
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ViewMode {
    #[default]
    List,
    Grid,
}
