//! Asset management for MageKit Explorer
//!
//! This module handles embedding and loading of static assets like icons and images.

use gpui_component::IconName;
use rust_embed::RustEmbed;

/// Embedded assets from the assets directory
#[derive(RustEmbed)]
#[folder = "assets/"]
#[include = "icons/*"]
pub struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Self::get(path)
            .map(|f| Some(f.data))
            .ok_or_else(|| anyhow::anyhow!("找不到资源文件: \"{}\"", path))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Self::iter()
            .filter_map(|p| {
                if p.starts_with(path) {
                    Some(gpui::SharedString::from(p.to_string()))
                } else {
                    None
                }
            })
            .collect())
    }
}

/// Get icon name for page navigation
pub fn page_icon(page: &str) -> IconName {
    match page {
        "explorer" => IconName::Folder,
        "search" => IconName::Search,
        "tasks" => IconName::Check,
        "plugins" => IconName::File,
        "settings" => IconName::Settings,
        _ => IconName::File,
    }
}

/// Get icon name for file types
pub fn file_icon(is_dir: bool, _extension: Option<&str>) -> IconName {
    if is_dir {
        IconName::Folder
    } else {
        IconName::File
    }
}
