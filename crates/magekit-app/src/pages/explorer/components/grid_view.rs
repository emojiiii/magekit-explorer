//! Grid view component with thumbnails

use gpui::prelude::*;
use gpui::*;
use gpui_component::scroll::ScrollableElement;
use magekit_core::FileEntry;
use magekit_thumbnail::{ThumbnailService, ThumbnailSize};
use std::sync::Arc;

use crate::state::ExplorerState;
use crate::theme::{rgb, ThemeColors};

const GRID_ITEM_SIZE: f32 = 120.0;
const GRID_GAP: f32 = 16.0;

pub struct GridView {
    state: ExplorerState,
    thumbnail_service: Arc<ThumbnailService>,
    theme: ThemeColors,
    on_navigate: Option<Arc<dyn Fn(std::path::PathBuf) + Send + Sync>>,
}

impl GridView {
    pub fn new(state: ExplorerState, thumbnail_service: Arc<ThumbnailService>, theme: ThemeColors) -> Self {
        Self {
            state,
            thumbnail_service,
            theme,
            on_navigate: None,
        }
    }

    pub fn on_navigate<F>(mut self, callback: F) -> Self
    where
        F: Fn(std::path::PathBuf) + Send + Sync + 'static,
    {
        self.on_navigate = Some(Arc::new(callback));
        self
    }

    fn render_grid_item(
        &self,
        index: usize,
        entry: &FileEntry,
    ) -> impl IntoElement {
        let is_selected = self.state.is_selected(index);
        let is_dir = entry.is_dir;
        let name = entry.name.clone();
        let path = entry.path.clone();

        // Request thumbnail for images
        let thumbnail_icon = if !is_dir && self.is_image_file(&path) {
            let _handle = self.thumbnail_service.request(&path, ThumbnailSize::Medium);
            // TODO: Actually display the thumbnail when ready
            "🖼️"
        } else if is_dir {
            "📁"
        } else {
            Self::file_icon(&name)
        };

        div()
            .w(px(GRID_ITEM_SIZE))
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .p_2()
            .rounded_md()
            .when(is_selected, |el| {
                el.bg(rgb(self.theme.accent())).text_color(rgb(0xFFFFFF))
            })
            .when(!is_selected, |el| {
                el.hover(|el| el.bg(rgb(self.theme.bg_hover())))
            })
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, {
                let on_navigate = self.on_navigate.clone();
                let path = path.clone();
                move |ev, _, _| {
                    if ev.click_count == 2 {
                        if let Some(ref callback) = on_navigate {
                            callback(path.clone());
                        }
                    }
                }
            })
            // Thumbnail/Icon area
            .child(
                div()
                    .w(px(GRID_ITEM_SIZE - 16.0))
                    .h(px(GRID_ITEM_SIZE - 16.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(self.theme.bg_secondary()))
                    .rounded_md()
                    .text_size(px(48.0))
                    .child(thumbnail_icon),
            )
            // File name
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .text_center()
                    .overflow_hidden()
                    .child(name),
            )
    }

    fn is_image_file(&self, path: &std::path::Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tiff" | "tif"
            )
        } else {
            false
        }
    }

    fn file_icon(name: &str) -> &'static str {
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        match ext.as_str() {
            // Images
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "ico" | "bmp" => "🖼️",
            // Videos
            "mp4" | "mov" | "avi" | "mkv" | "webm" | "flv" => "🎬",
            // Audio
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" => "🎵",
            // Documents
            "pdf" => "📕",
            "doc" | "docx" => "📘",
            "xls" | "xlsx" => "📗",
            "ppt" | "pptx" => "📙",
            "txt" | "md" | "rtf" => "📝",
            // Code
            "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "go" | "java" | "c" | "cpp" | "h"
            | "hpp" | "swift" | "kt" | "rb" | "php" => "💻",
            "html" | "css" | "scss" | "sass" | "less" => "🌐",
            "json" | "yaml" | "yml" | "toml" | "xml" => "⚙️",
            // Archives
            "zip" | "tar" | "gz" | "rar" | "7z" | "bz2" => "📦",
            // Executables
            "exe" | "app" | "dmg" | "pkg" | "deb" | "rpm" => "⚡",
            // Default
            _ => "📄",
        }
    }
}

impl Render for GridView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let total_count = self.state.visible_count();

        if total_count == 0 {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(0x606060))
                .child("Empty folder")
                .into_any_element();
        }

        // Collect entries for rendering
        let entries: Vec<_> = (0..total_count)
            .filter_map(|i| self.state.get_entry(i).cloned().map(|e| (i, e)))
            .collect();

        div()
            .size_full()
            .overflow_y_scrollbar()
            .p_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(GRID_GAP))
                    .children(
                        entries
                            .into_iter()
                            .map(|(i, entry)| self.render_grid_item(i, &entry)),
                    ),
            )
            .into_any_element()
    }
}
