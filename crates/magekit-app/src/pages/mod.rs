//! Page definitions and routing for MageKit Explorer

use gpui::*;
use gpui_component::IconName;

mod explorer;
mod search;
pub mod tasks;
mod plugins;
mod settings;

pub use explorer::ExplorerPage;
pub use search::SearchPage;
pub use tasks::TasksPage;
pub use plugins::PluginsPage;
pub use settings::SettingsPage;

/// Page enumeration for navigation
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum PageKind {
    Explorer,
    Search,
    Tasks,
    Plugins,
    Settings,
}

impl PageKind {
    /// Get the display label for this page
    pub fn label(&self) -> &'static str {
        match self {
            Self::Explorer => "浏览器",
            Self::Search => "搜索",
            Self::Tasks => "任务",
            Self::Plugins => "插件",
            Self::Settings => "设置",
        }
    }

    /// Get the icon name for this page
    pub fn icon_name(&self) -> IconName {
        match self {
            Self::Explorer => IconName::Folder,
            Self::Search => IconName::Search,
            Self::Tasks => IconName::Check,
            Self::Plugins => IconName::File,
            Self::Settings => IconName::Settings,
        }
    }

    /// Get all available pages
    pub fn all() -> Vec<PageKind> {
        vec![
            Self::Explorer,
            Self::Search,
            Self::Tasks,
            Self::Plugins,
            Self::Settings,
        ]
    }
}

/// Trait for page components
pub trait Page: Render {
    /// Get the page kind
    fn page_kind(&self) -> PageKind;

    /// Called when the page becomes active
    fn on_activate(&mut self, _cx: &mut Context<Self>) {}

    /// Called when the page becomes inactive
    fn on_deactivate(&mut self, _cx: &mut Context<Self>) {}
}
