//! File list component with virtual scrolling

use gpui::prelude::*;
use gpui::*;
use magekit_core::FileEntry;
use std::sync::Arc;

use crate::state::ExplorerState;

const ROW_HEIGHT: f32 = 28.0;

pub struct FileList {
    state: ExplorerState,
    on_navigate: Option<Arc<dyn Fn(std::path::PathBuf) + Send + Sync>>,
}

impl FileList {
    pub fn new(state: ExplorerState) -> Self {
        Self {
            state,
            on_navigate: None,
        }
    }

    pub fn update_state(&mut self, state: ExplorerState) {
        self.state = state;
    }

    pub fn on_navigate<F>(mut self, callback: F) -> Self
    where
        F: Fn(std::path::PathBuf) + Send + Sync + 'static,
    {
        self.on_navigate = Some(Arc::new(callback));
        self
    }

    fn render_row(
        &self,
        index: usize,
        entry: &FileEntry,
    ) -> impl IntoElement {
        let is_selected = self.state.is_selected(index);
        let is_dir = entry.is_dir;
        let name = entry.name.clone();
        let size = entry.human_size();
        let path = entry.path.clone();
        let is_cut = self.state.is_cut_operation()
            && self
                .state
                .clipboard
                .as_ref()
                .map(|c| c.paths.contains(&path))
                .unwrap_or(false);

        div()
            .h(px(ROW_HEIGHT))
            .w_full()
            .flex()
            .items_center()
            .px_3()
            .gap_3()
            .when(is_selected, |el| el.bg(rgb(0x094771)))
            .when(!is_selected, |el| el.hover(|el| el.bg(rgb(0x2a2d2e))))
            .when(is_cut, |el| el.opacity(0.5))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, {
                let on_navigate = self.on_navigate.clone();
                let path = path.clone();
                move |ev, _, _| {
                    // Check for double click
                    if ev.click_count == 2 {
                        // Double click - navigate to directory or open file
                        if path.is_dir() {
                            if let Some(ref callback) = on_navigate {
                                callback(path.clone());
                            }
                        } else {
                            // Open file with default application
                            let _ = open::that(&path);
                        }
                    }
                }
            })
            // Icon
            .child(
                div()
                    .w(px(20.0))
                    .flex()
                    .justify_center()
                    .child(if is_dir { "📁" } else { Self::file_icon(&name) }),
            )
            // Name
            .child(div().flex_1().overflow_hidden().child(name))
            // Size
            .child(
                div()
                    .w(px(80.0))
                    .flex()
                    .justify_end()
                    .text_color(rgb(0x808080))
                    .child(size),
            )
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

impl Render for FileList {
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

        // Header
        let header = div()
            .h(px(ROW_HEIGHT))
            .w_full()
            .flex()
            .items_center()
            .px_3()
            .gap_3()
            .bg(rgb(0x2d2d2d))
            .border_b_1()
            .border_color(rgb(0x3d3d3d))
            .text_xs()
            .text_color(rgb(0x808080))
            .child(div().w(px(20.0)))
            .child(div().flex_1().child("Name"))
            .child(div().w(px(80.0)).flex().justify_end().child("Size"));

        // Collect entries for rendering
        let entries: Vec<_> = (0..total_count)
            .filter_map(|i| self.state.get_entry(i).cloned().map(|e| (i, e)))
            .collect();

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .id("file-list-scroll")
                    .flex_1()
                    .overflow_scroll()
                    .children(
                        entries
                            .into_iter()
                            .map(|(i, entry)| self.render_row(i, &entry)),
                    ),
            )
            .into_any_element()
    }
}
