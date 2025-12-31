//! Application paths and directories

use std::path::PathBuf;

/// Application paths helper
pub struct AppPaths;

impl AppPaths {
    /// Get the application data directory (~/.magekit)
    pub fn data_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".magekit")
    }

    /// Get the config file path
    pub fn config_file() -> PathBuf {
        Self::data_dir().join("config.json")
    }

    /// Get the state file path (for session restore)
    pub fn state_file() -> PathBuf {
        Self::data_dir().join("state.json")
    }

    /// Get the logs directory
    pub fn logs_dir() -> PathBuf {
        Self::data_dir().join("logs")
    }

    /// Get the cache directory
    pub fn cache_dir() -> PathBuf {
        Self::data_dir().join("cache")
    }

    /// Get the thumbnails cache directory
    pub fn thumbnails_dir() -> PathBuf {
        Self::cache_dir().join("thumbnails")
    }

    /// Get the search index directory
    pub fn index_dir() -> PathBuf {
        Self::data_dir().join("index")
    }

    /// Get the plugins directory
    pub fn plugins_dir() -> PathBuf {
        Self::data_dir().join("plugins")
    }

    /// Get the crash reports directory
    pub fn crash_reports_dir() -> std::io::Result<PathBuf> {
        let dir = Self::data_dir().join("crash_reports");
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    /// Ensure all application directories exist
    pub fn ensure_dirs() -> std::io::Result<()> {
        std::fs::create_dir_all(Self::data_dir())?;
        std::fs::create_dir_all(Self::logs_dir())?;
        std::fs::create_dir_all(Self::cache_dir())?;
        std::fs::create_dir_all(Self::thumbnails_dir())?;
        std::fs::create_dir_all(Self::index_dir())?;
        std::fs::create_dir_all(Self::plugins_dir())?;
        let _ = Self::crash_reports_dir(); // Create crash reports dir
        Ok(())
    }

    /// Get common system directories
    pub fn home_dir() -> Option<PathBuf> {
        dirs::home_dir()
    }

    pub fn desktop_dir() -> Option<PathBuf> {
        dirs::desktop_dir()
    }

    pub fn downloads_dir() -> Option<PathBuf> {
        dirs::download_dir()
    }

    pub fn documents_dir() -> Option<PathBuf> {
        dirs::document_dir()
    }

    pub fn pictures_dir() -> Option<PathBuf> {
        dirs::picture_dir()
    }

    pub fn music_dir() -> Option<PathBuf> {
        dirs::audio_dir()
    }

    pub fn videos_dir() -> Option<PathBuf> {
        dirs::video_dir()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paths() {
        let data_dir = AppPaths::data_dir();
        assert!(data_dir.ends_with(".magekit"));

        let config_file = AppPaths::config_file();
        assert!(config_file.ends_with("config.json"));
    }
}
