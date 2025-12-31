//! macOS QuickLook integration for thumbnail generation

use magekit_core::Result;
use std::path::Path;

use crate::generator::{ThumbnailData, ThumbnailGenerator};

/// QuickLook-based thumbnail generator for macOS
pub struct QuickLookGenerator;

impl QuickLookGenerator {
    pub fn new() -> Self {
        Self
    }

    fn is_supported_format(path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(
                ext.as_str(),
                "mp4" | "mov" | "mkv" | "avi" | "pdf" | "doc" | "docx" | "ppt" | "pptx"
                    | "xls" | "xlsx" | "heic" | "heif" | "cr2" | "nef" | "arw"
            )
        } else {
            false
        }
    }
}

impl ThumbnailGenerator for QuickLookGenerator {
    fn can_generate(&self, path: &Path) -> bool {
        Self::is_supported_format(path)
    }

    fn generate(&self, _path: &Path, _size: u32) -> Result<ThumbnailData> {
        // TODO: Implement QuickLook integration using objc2
        // For now, return an error
        Err(magekit_core::Error::Thumbnail(
            "QuickLook integration not yet implemented".to_string(),
        ))
    }
}

impl Default for QuickLookGenerator {
    fn default() -> Self {
        Self::new()
    }
}
