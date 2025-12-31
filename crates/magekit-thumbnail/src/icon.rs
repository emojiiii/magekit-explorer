//! Icon service for file type icons and application icons
//!
//! This module provides:
//! - File type icon mapping
//! - macOS application icon extraction using NSWorkspace
//! - Icon protocol handling (icon://)

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

#[cfg(target_os = "macos")]
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSBitmapImageRep, NSImage, NSWorkspace};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSData, NSString};

/// Icon type enumeration
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IconType {
    /// File type icon (based on extension)
    FileType(String),
    /// Application icon
    Application(PathBuf),
    /// System icon (folder, document, etc.)
    System(SystemIcon),
}

/// System icon types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemIcon {
    Folder,
    Document,
    Application,
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Unknown,
}

impl SystemIcon {
    /// Get system icon from file extension
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            // Images
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "tiff" | "svg" => Self::Image,
            // Videos
            "mp4" | "mov" | "avi" | "mkv" | "webm" | "flv" | "wmv" => Self::Video,
            // Audio
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => Self::Audio,
            // Archives
            "zip" | "tar" | "gz" | "rar" | "7z" | "bz2" | "xz" => Self::Archive,
            // Code
            "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "c" | "cpp" | "h" | "hpp" | "java"
            | "go" | "rb" | "php" | "swift" | "kt" | "scala" | "html" | "css" | "scss"
            | "json" | "yaml" | "yml" | "toml" | "xml" | "md" | "sh" | "bash" | "zsh" => Self::Code,
            // Applications
            "app" | "exe" | "dmg" | "pkg" => Self::Application,
            // Default
            _ => Self::Document,
        }
    }
}

/// Icon data - raw image bytes
#[derive(Debug, Clone)]
pub struct IconData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub format: IconFormat,
}

/// Icon format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconFormat {
    Png,
    Rgba,
}

/// Icon service for managing and caching icons
pub struct IconService {
    /// Cache for loaded icons
    cache: RwLock<HashMap<IconType, Arc<IconData>>>,
    /// Default icon size
    icon_size: u32,
}

impl IconService {
    /// Create a new icon service
    pub fn new(icon_size: u32) -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            icon_size,
        }
    }

    /// Get icon for a file path
    pub fn get_icon_for_path(&self, path: &Path) -> Option<Arc<IconData>> {
        let icon_type = self.determine_icon_type(path);
        self.get_icon(&icon_type)
    }

    /// Determine icon type for a path
    fn determine_icon_type(&self, path: &Path) -> IconType {
        if path.is_dir() {
            // Check if it's an application bundle
            if path.extension().map(|e| e == "app").unwrap_or(false) {
                return IconType::Application(path.to_path_buf());
            }
            return IconType::System(SystemIcon::Folder);
        }

        // Get extension
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            IconType::FileType(ext.to_lowercase())
        } else {
            IconType::System(SystemIcon::Document)
        }
    }

    /// Get icon by type
    pub fn get_icon(&self, icon_type: &IconType) -> Option<Arc<IconData>> {
        // Check cache first
        {
            let cache = self.cache.read().ok()?;
            if let Some(icon) = cache.get(icon_type) {
                return Some(icon.clone());
            }
        }

        // Generate icon
        let icon = self.generate_icon(icon_type)?;
        let icon = Arc::new(icon);

        // Cache it
        if let Ok(mut cache) = self.cache.write() {
            cache.insert(icon_type.clone(), icon.clone());
        }

        Some(icon)
    }

    /// Generate icon for a type
    fn generate_icon(&self, icon_type: &IconType) -> Option<IconData> {
        match icon_type {
            IconType::Application(path) => self.get_app_icon(path),
            IconType::FileType(ext) => self.get_file_type_icon(ext),
            IconType::System(system_icon) => self.get_system_icon(*system_icon),
        }
    }

    /// Get application icon (macOS)
    #[cfg(target_os = "macos")]
    fn get_app_icon(&self, path: &Path) -> Option<IconData> {
        unsafe {
            let workspace = NSWorkspace::sharedWorkspace();
            let path_str = NSString::from_str(path.to_str()?);
            let image = workspace.iconForFile(&path_str);
            self.nsimage_to_icon_data(&image)
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn get_app_icon(&self, _path: &Path) -> Option<IconData> {
        None
    }

    /// Get file type icon (macOS)
    #[cfg(target_os = "macos")]
    #[allow(deprecated)]
    fn get_file_type_icon(&self, ext: &str) -> Option<IconData> {
        unsafe {
            let workspace = NSWorkspace::sharedWorkspace();
            let ext_str = NSString::from_str(ext);
            let image = workspace.iconForFileType(&ext_str);
            self.nsimage_to_icon_data(&image)
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn get_file_type_icon(&self, _ext: &str) -> Option<IconData> {
        None
    }

    /// Get system icon
    fn get_system_icon(&self, _icon: SystemIcon) -> Option<IconData> {
        // For now, return None - we'll use gpui-component icons instead
        None
    }

    /// Convert NSImage to IconData (macOS)
    #[cfg(target_os = "macos")]
    fn nsimage_to_icon_data(&self, image: &NSImage) -> Option<IconData> {
        unsafe {
            use objc2_foundation::NSSize;

            // Set the size
            let size = NSSize::new(self.icon_size as f64, self.icon_size as f64);
            image.setSize(size);

            // Get TIFF representation
            let tiff_data: Option<Retained<NSData>> = image.TIFFRepresentation();
            let tiff_data = tiff_data?;

            // Create bitmap rep from TIFF
            let bitmap_rep = NSBitmapImageRep::imageRepWithData(&tiff_data)?;

            // Get PNG data
            use objc2_app_kit::NSBitmapImageFileType;
            let png_data = bitmap_rep.representationUsingType_properties(
                NSBitmapImageFileType::PNG,
                &objc2_foundation::NSDictionary::new(),
            )?;

            let len = png_data.len();
            let bytes = png_data.bytes();
            let data = std::slice::from_raw_parts(bytes.as_ptr(), len).to_vec();

            Some(IconData {
                data,
                width: self.icon_size,
                height: self.icon_size,
                format: IconFormat::Png,
            })
        }
    }

    /// Clear the icon cache
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.write() {
            cache.clear();
        }
    }
}

/// Parse icon:// protocol URL
/// Format: icon://type/value
/// Examples:
///   - icon://file/rs (file type icon for .rs)
///   - icon://app//Applications/Safari.app (app icon)
///   - icon://system/folder (system folder icon)
pub fn parse_icon_url(url: &str) -> Option<IconType> {
    if !url.starts_with("icon://") {
        return None;
    }

    let path = &url[7..]; // Remove "icon://"
    let parts: Vec<&str> = path.splitn(2, '/').collect();

    if parts.len() < 2 {
        return None;
    }

    match parts[0] {
        "file" => Some(IconType::FileType(parts[1].to_string())),
        "app" => Some(IconType::Application(PathBuf::from(parts[1]))),
        "system" => {
            let icon = match parts[1] {
                "folder" => SystemIcon::Folder,
                "document" => SystemIcon::Document,
                "application" => SystemIcon::Application,
                "image" => SystemIcon::Image,
                "video" => SystemIcon::Video,
                "audio" => SystemIcon::Audio,
                "archive" => SystemIcon::Archive,
                "code" => SystemIcon::Code,
                _ => SystemIcon::Unknown,
            };
            Some(IconType::System(icon))
        }
        _ => None,
    }
}

/// Generate icon:// URL for a path
pub fn icon_url_for_path(path: &Path) -> String {
    if path.is_dir() {
        if path.extension().map(|e| e == "app").unwrap_or(false) {
            return format!("icon://app/{}", path.display());
        }
        return "icon://system/folder".to_string();
    }

    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        format!("icon://file/{}", ext.to_lowercase())
    } else {
        "icon://system/document".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_icon_url() {
        assert_eq!(
            parse_icon_url("icon://file/rs"),
            Some(IconType::FileType("rs".to_string()))
        );
        assert_eq!(
            parse_icon_url("icon://system/folder"),
            Some(IconType::System(SystemIcon::Folder))
        );
        assert_eq!(parse_icon_url("invalid"), None);
    }

    #[test]
    fn test_icon_url_for_path() {
        assert_eq!(
            icon_url_for_path(Path::new("/test/file.rs")),
            "icon://file/rs"
        );
        assert_eq!(
            icon_url_for_path(Path::new("/test/folder")),
            "icon://system/folder"
        );
    }

    #[test]
    fn test_system_icon_from_extension() {
        assert_eq!(SystemIcon::from_extension("png"), SystemIcon::Image);
        assert_eq!(SystemIcon::from_extension("mp4"), SystemIcon::Video);
        assert_eq!(SystemIcon::from_extension("rs"), SystemIcon::Code);
        assert_eq!(SystemIcon::from_extension("zip"), SystemIcon::Archive);
    }
}
