//! Application configuration

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::file_entry::{SortState, ViewMode};
use crate::paths::AppPaths;

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// UI settings
    pub ui: UiConfig,
    /// File browser settings
    pub browser: BrowserConfig,
    /// Thumbnail settings
    pub thumbnail: ThumbnailConfig,
    /// Search settings
    pub search: SearchConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ui: UiConfig::default(),
            browser: BrowserConfig::default(),
            thumbnail: ThumbnailConfig::default(),
            search: SearchConfig::default(),
        }
    }
}

impl Config {
    /// Load config from file, or create default if not exists
    pub fn load() -> crate::Result<Self> {
        let config_path = AppPaths::config_file();

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }

    /// Save config to file
    pub fn save(&self) -> crate::Result<()> {
        let config_path = AppPaths::config_file();

        // Ensure parent directory exists
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }
}

/// UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Theme name
    pub theme: String,
    /// Font size
    pub font_size: f32,
    /// Show hidden files
    pub show_hidden: bool,
    /// Show file extensions
    pub show_extensions: bool,
    /// Sidebar width
    pub sidebar_width: f32,
    /// Preview panel width
    pub preview_width: f32,
    /// Show preview panel
    pub show_preview: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            font_size: 13.0,
            show_hidden: false,
            show_extensions: true,
            sidebar_width: 200.0,
            preview_width: 300.0,
            show_preview: true,
        }
    }
}

/// File browser configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    /// Default view mode
    pub default_view: ViewMode,
    /// Default sort state
    pub default_sort: SortState,
    /// Confirm before delete
    pub confirm_delete: bool,
    /// Use trash instead of permanent delete
    pub use_trash: bool,
    /// Double click to open
    pub double_click_open: bool,
    /// Favorite paths
    pub favorites: Vec<PathBuf>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            default_view: ViewMode::List,
            default_sort: SortState::default(),
            confirm_delete: true,
            use_trash: true,
            double_click_open: true,
            favorites: vec![],
        }
    }
}

/// Thumbnail configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailConfig {
    /// Enable thumbnails
    pub enabled: bool,
    /// Memory cache size in MB
    pub memory_cache_mb: usize,
    /// Disk cache size in MB
    pub disk_cache_mb: usize,
    /// Thumbnail size for list view
    pub list_size: u32,
    /// Thumbnail size for grid view
    pub grid_size: u32,
}

impl Default for ThumbnailConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            memory_cache_mb: 100,
            disk_cache_mb: 500,
            list_size: 64,
            grid_size: 128,
        }
    }
}

/// Search configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchConfig {
    /// Enable indexing
    pub indexing_enabled: bool,
    /// Index roots (directories to index)
    pub index_roots: Vec<PathBuf>,
    /// Max file size to index content (in bytes)
    pub max_content_size: u64,
    /// File patterns to exclude from indexing
    pub exclude_patterns: Vec<String>,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            indexing_enabled: false,
            index_roots: vec![],
            max_content_size: 10 * 1024 * 1024, // 10MB
            exclude_patterns: vec![
                "*.git/*".to_string(),
                "node_modules/*".to_string(),
                "target/*".to_string(),
                "*.pyc".to_string(),
                "*.o".to_string(),
            ],
        }
    }
}
