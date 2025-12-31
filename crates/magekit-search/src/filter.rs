//! File name filtering for current directory
//!
//! Provides instant filtering of files by name pattern.
//! Supports special filter syntax:
//! - `type:dir` or `type:directory` - Only directories
//! - `type:file` - Only files
//! - `type:image` - Image files
//! - `type:video` - Video files
//! - `type:audio` - Audio files
//! - `type:doc` or `type:document` - Document files
//! - `type:archive` - Archive files
//! - `type:code` - Code files
//! - `path:pattern` - Filter by path pattern

use magekit_core::FileEntry;

/// Filter options for file search
#[derive(Debug, Clone, Default)]
pub struct FilterOptions {
    /// Search query (file name pattern)
    pub query: String,
    /// Case sensitive search
    pub case_sensitive: bool,
    /// Filter by file type
    pub file_type: Option<FileTypeFilter>,
    /// Filter by path pattern
    pub path_pattern: Option<String>,
}

/// Parsed filter query
#[derive(Debug, Clone, Default)]
pub struct ParsedFilter {
    /// Plain text query (file name pattern)
    pub query: String,
    /// File type filter from `type:` prefix
    pub file_type: Option<FileTypeFilter>,
    /// Path pattern from `path:` prefix
    pub path_pattern: Option<String>,
}

impl ParsedFilter {
    /// Parse a filter query string into structured filter options
    pub fn parse(input: &str) -> Self {
        let mut result = ParsedFilter::default();
        let mut remaining_parts = Vec::new();

        for part in input.split_whitespace() {
            if let Some(type_value) = part.strip_prefix("type:") {
                result.file_type = parse_file_type(type_value);
            } else if let Some(path_value) = part.strip_prefix("path:") {
                result.path_pattern = Some(path_value.to_string());
            } else {
                remaining_parts.push(part);
            }
        }

        result.query = remaining_parts.join(" ");
        result
    }

    /// Convert to FilterOptions
    pub fn to_filter_options(&self) -> FilterOptions {
        FilterOptions {
            query: self.query.clone(),
            case_sensitive: false,
            file_type: self.file_type,
            path_pattern: self.path_pattern.clone(),
        }
    }
}

fn parse_file_type(value: &str) -> Option<FileTypeFilter> {
    match value.to_lowercase().as_str() {
        "dir" | "directory" | "folder" => Some(FileTypeFilter::Directory),
        "file" => Some(FileTypeFilter::File),
        "image" | "img" | "photo" => Some(FileTypeFilter::Image),
        "video" | "vid" | "movie" => Some(FileTypeFilter::Video),
        "audio" | "music" | "sound" => Some(FileTypeFilter::Audio),
        "doc" | "document" | "text" => Some(FileTypeFilter::Document),
        "archive" | "zip" | "compressed" => Some(FileTypeFilter::Archive),
        "code" | "source" | "src" => Some(FileTypeFilter::Code),
        _ => None,
    }
}

/// File type filter
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTypeFilter {
    /// Only directories
    Directory,
    /// Only files
    File,
    /// Image files
    Image,
    /// Video files
    Video,
    /// Audio files
    Audio,
    /// Document files
    Document,
    /// Archive files
    Archive,
    /// Code files
    Code,
}

impl FileTypeFilter {
    /// Check if a file entry matches this filter
    pub fn matches(&self, entry: &FileEntry) -> bool {
        match self {
            FileTypeFilter::Directory => entry.is_dir,
            FileTypeFilter::File => !entry.is_dir,
            FileTypeFilter::Image => {
                !entry.is_dir && is_image_extension(entry.path.extension())
            }
            FileTypeFilter::Video => {
                !entry.is_dir && is_video_extension(entry.path.extension())
            }
            FileTypeFilter::Audio => {
                !entry.is_dir && is_audio_extension(entry.path.extension())
            }
            FileTypeFilter::Document => {
                !entry.is_dir && is_document_extension(entry.path.extension())
            }
            FileTypeFilter::Archive => {
                !entry.is_dir && is_archive_extension(entry.path.extension())
            }
            FileTypeFilter::Code => {
                !entry.is_dir && is_code_extension(entry.path.extension())
            }
        }
    }
}

fn is_image_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "tiff" | "svg" | "heic" | "heif")
    )
}

fn is_video_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v")
    )
}

fn is_audio_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma")
    )
}

fn is_document_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "rtf" | "odt" | "ods" | "odp")
    )
}

fn is_archive_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "dmg" | "iso")
    )
}

fn is_code_extension(ext: Option<&std::ffi::OsStr>) -> bool {
    matches!(
        ext.and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "c" | "cpp" | "h" | "hpp" | "java" | "go" | "rb" | "php" | "swift" | "kt" | "scala" | "html" | "css" | "scss" | "json" | "yaml" | "yml" | "toml" | "xml" | "sh" | "bash" | "zsh" | "sql" | "md")
    )
}

/// Filter file entries by the given options
pub fn filter_entries(entries: &[FileEntry], options: &FilterOptions) -> Vec<FileEntry> {
    entries
        .iter()
        .filter(|entry| matches_filter(entry, options))
        .cloned()
        .collect()
}

/// Check if a file entry matches the filter options
pub fn matches_filter(entry: &FileEntry, options: &FilterOptions) -> bool {
    // Check file type filter
    if let Some(ref file_type) = options.file_type {
        if !file_type.matches(entry) {
            return false;
        }
    }

    // Check name pattern
    if !options.query.is_empty() {
        let name = entry
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        let matches = if options.case_sensitive {
            name.contains(&options.query)
        } else {
            name.to_lowercase().contains(&options.query.to_lowercase())
        };

        if !matches {
            return false;
        }
    }

    // Check path pattern
    if let Some(ref pattern) = options.path_pattern {
        let path_str = entry.path.to_string_lossy();
        let matches = if options.case_sensitive {
            path_str.contains(pattern)
        } else {
            path_str.to_lowercase().contains(&pattern.to_lowercase())
        };

        if !matches {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_entry(path: &str, is_dir: bool) -> FileEntry {
        let path_buf = PathBuf::from(path);
        let name = path_buf
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let extension = if !is_dir {
            path_buf.extension().map(|e| e.to_string_lossy().to_string())
        } else {
            None
        };

        FileEntry {
            path: path_buf,
            name,
            extension,
            is_dir,
            size: 0,
            modified: None,
            created: None,
            is_hidden: false,
            is_symlink: false,
            is_readonly: false,
        }
    }

    #[test]
    fn test_filter_by_name() {
        let entries = vec![
            make_entry("/test/foo.txt", false),
            make_entry("/test/bar.txt", false),
            make_entry("/test/foobar.rs", false),
        ];

        let options = FilterOptions {
            query: "foo".to_string(),
            ..Default::default()
        };

        let filtered = filter_entries(&entries, &options);
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_filter_by_type() {
        let entries = vec![
            make_entry("/test/dir", true),
            make_entry("/test/file.txt", false),
        ];

        let options = FilterOptions {
            file_type: Some(FileTypeFilter::Directory),
            ..Default::default()
        };

        let filtered = filter_entries(&entries, &options);
        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].is_dir);
    }

    #[test]
    fn test_parse_filter_type() {
        let parsed = ParsedFilter::parse("type:dir");
        assert_eq!(parsed.file_type, Some(FileTypeFilter::Directory));
        assert!(parsed.query.is_empty());
    }

    #[test]
    fn test_parse_filter_path() {
        let parsed = ParsedFilter::parse("path:src");
        assert_eq!(parsed.path_pattern, Some("src".to_string()));
        assert!(parsed.query.is_empty());
    }

    #[test]
    fn test_parse_filter_combined() {
        let parsed = ParsedFilter::parse("type:code path:src main");
        assert_eq!(parsed.file_type, Some(FileTypeFilter::Code));
        assert_eq!(parsed.path_pattern, Some("src".to_string()));
        assert_eq!(parsed.query, "main");
    }

    #[test]
    fn test_parse_filter_plain_query() {
        let parsed = ParsedFilter::parse("hello world");
        assert_eq!(parsed.file_type, None);
        assert_eq!(parsed.path_pattern, None);
        assert_eq!(parsed.query, "hello world");
    }
}
