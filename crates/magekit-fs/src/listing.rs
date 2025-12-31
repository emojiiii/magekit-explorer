//! Directory listing functionality

use magekit_core::{FileEntry, Result, SortState};
use std::path::{Path, PathBuf};
use tracing::{debug, instrument, warn};

/// Directory listing service
pub struct DirectoryListing;

impl DirectoryListing {
    /// List contents of a directory
    #[instrument(skip_all, fields(path = %path.as_ref().display()))]
    pub fn list(path: impl AsRef<Path>) -> Result<Vec<FileEntry>> {
        let path = path.as_ref();
        debug!("Listing directory");

        let mut entries = Vec::new();

        let read_dir = std::fs::read_dir(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                magekit_core::Error::FileNotFound {
                    path: path.to_path_buf(),
                }
            } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                magekit_core::Error::PermissionDenied {
                    path: path.to_path_buf(),
                }
            } else {
                magekit_core::Error::Io(e)
            }
        })?;

        for entry in read_dir {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    match entry.metadata() {
                        Ok(metadata) => {
                            entries.push(FileEntry::from_path(path, &metadata));
                        }
                        Err(e) => {
                            warn!("Failed to get metadata for {:?}: {}", path, e);
                        }
                    }
                }
                Err(e) => {
                    warn!("Failed to read directory entry: {}", e);
                }
            }
        }

        debug!("Listed {} entries", entries.len());
        Ok(entries)
    }

    /// List contents of a directory with sorting
    pub fn list_sorted(path: impl AsRef<Path>, sort: &SortState) -> Result<Vec<FileEntry>> {
        let mut entries = Self::list(path)?;
        entries.sort_by(|a, b| sort.compare(a, b));
        Ok(entries)
    }

    /// List contents of a directory, filtering hidden files
    pub fn list_filtered(
        path: impl AsRef<Path>,
        sort: &SortState,
        show_hidden: bool,
    ) -> Result<Vec<FileEntry>> {
        let mut entries = Self::list(path)?;

        if !show_hidden {
            entries.retain(|e| !e.is_hidden);
        }

        entries.sort_by(|a, b| sort.compare(a, b));
        Ok(entries)
    }

    /// Get parent directory
    pub fn parent(path: impl AsRef<Path>) -> Option<PathBuf> {
        path.as_ref().parent().map(|p| p.to_path_buf())
    }

    /// Check if path is a directory
    pub fn is_dir(path: impl AsRef<Path>) -> bool {
        path.as_ref().is_dir()
    }

    /// Check if path exists
    pub fn exists(path: impl AsRef<Path>) -> bool {
        path.as_ref().exists()
    }

    /// Get file entry for a single path
    pub fn get_entry(path: impl AsRef<Path>) -> Result<FileEntry> {
        let path = path.as_ref();
        let metadata = std::fs::metadata(path)?;
        Ok(FileEntry::from_path(path.to_path_buf(), &metadata))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_list_directory() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        std::fs::write(&file_path, "test").unwrap();

        let entries = DirectoryListing::list(dir.path()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "test.txt");
    }

    #[test]
    fn test_list_sorted() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("b.txt"), "b").unwrap();
        std::fs::write(dir.path().join("a.txt"), "a").unwrap();

        let sort = SortState::default();
        let entries = DirectoryListing::list_sorted(dir.path(), &sort).unwrap();

        assert_eq!(entries[0].name, "a.txt");
        assert_eq!(entries[1].name, "b.txt");
    }
}
