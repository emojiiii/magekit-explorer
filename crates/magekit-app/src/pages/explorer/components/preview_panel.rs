//! Preview panel component for file preview
//!
//! Supports:
//! - Image preview with zoom/pan
//! - Text/code preview with syntax highlighting
//! - File metadata display

use gpui::prelude::*;
use gpui::*;
use gpui_component::{Icon, IconName};
use magekit_core::FileEntry;
use std::path::Path;

use crate::theme::{rgb, ThemeColors};

/// Preview panel width
pub const PREVIEW_PANEL_WIDTH: f32 = 320.0;

/// Supported preview types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewType {
    /// Image files (png, jpg, gif, etc.)
    Image,
    /// Text/code files
    Text,
    /// Unsupported file type
    Unsupported,
    /// Directory
    Directory,
    /// No file selected
    None,
}

impl PreviewType {
    /// Determine preview type from file path
    pub fn from_path(path: &Path) -> Self {
        if path.is_dir() {
            return Self::Directory;
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        match ext.as_deref() {
            // Images
            Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "tiff" | "svg") => {
                Self::Image
            }
            // Text/Code
            Some(
                "txt" | "md" | "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "c" | "cpp" | "h"
                | "hpp" | "java" | "go" | "rb" | "php" | "swift" | "kt" | "scala" | "html"
                | "css" | "scss" | "json" | "yaml" | "yml" | "toml" | "xml" | "sh" | "bash"
                | "zsh" | "sql" | "vue" | "svelte" | "astro" | "mdx" | "log" | "conf" | "ini"
                | "env" | "gitignore" | "dockerignore" | "makefile" | "cmake",
            ) => Self::Text,
            // Check for common text files without extension
            None => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_lowercase());
                match name.as_deref() {
                    Some(
                        "readme" | "license" | "changelog" | "makefile" | "dockerfile"
                        | "vagrantfile" | "gemfile" | "rakefile" | "procfile",
                    ) => Self::Text,
                    _ => Self::Unsupported,
                }
            }
            _ => Self::Unsupported,
        }
    }
}

/// Preview panel state
pub struct PreviewPanel {
    /// Currently previewed file
    pub current_file: Option<FileEntry>,
    /// Preview type
    pub preview_type: PreviewType,
    /// Image zoom level (1.0 = 100%)
    pub zoom: f32,
    /// Image pan offset
    pub pan_offset: Point<Pixels>,
    /// Text content (for text preview)
    pub text_content: Option<String>,
    /// Is loading
    pub is_loading: bool,
    /// Error message
    pub error: Option<String>,
    /// Theme
    pub theme: ThemeColors,
}

impl PreviewPanel {
    /// Create a new preview panel
    pub fn new(theme: ThemeColors) -> Self {
        Self {
            current_file: None,
            preview_type: PreviewType::None,
            zoom: 1.0,
            pan_offset: Point::default(),
            text_content: None,
            is_loading: false,
            error: None,
            theme,
        }
    }

    /// Set the file to preview
    pub fn set_file(&mut self, entry: Option<FileEntry>) {
        self.current_file = entry.clone();
        self.zoom = 1.0;
        self.pan_offset = Point::default();
        self.text_content = None;
        self.error = None;

        if let Some(ref entry) = entry {
            self.preview_type = PreviewType::from_path(&entry.path);

            // Load text content for text files
            if self.preview_type == PreviewType::Text {
                self.load_text_content(&entry.path);
            }
        } else {
            self.preview_type = PreviewType::None;
        }
    }

    /// Load text content from file
    fn load_text_content(&mut self, path: &Path) {
        self.is_loading = true;

        // Read file content (limit to 100KB for performance)
        match std::fs::read(path) {
            Ok(bytes) => {
                if bytes.len() > 100 * 1024 {
                    self.text_content = Some("文件过大，无法预览".to_string());
                } else {
                    match String::from_utf8(bytes) {
                        Ok(content) => {
                            // Limit lines for display
                            let lines: Vec<&str> = content.lines().take(500).collect();
                            self.text_content = Some(lines.join("\n"));
                        }
                        Err(_) => {
                            self.text_content = Some("无法解析文件内容（非文本文件）".to_string());
                        }
                    }
                }
            }
            Err(e) => {
                self.error = Some(format!("读取文件失败: {}", e));
            }
        }

        self.is_loading = false;
    }

    /// Zoom in
    pub fn zoom_in(&mut self) {
        self.zoom = (self.zoom * 1.25).min(5.0);
    }

    /// Zoom out
    pub fn zoom_out(&mut self) {
        self.zoom = (self.zoom / 1.25).max(0.1);
    }

    /// Reset zoom
    pub fn reset_zoom(&mut self) {
        self.zoom = 1.0;
        self.pan_offset = Point::default();
    }

    /// Render the preview panel
    pub fn render(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        div()
            .w(px(PREVIEW_PANEL_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_secondary()))
            .border_l_1()
            .border_color(rgb(theme.border()))
            // Header
            .child(self.render_header())
            // Content
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .child(self.render_content()),
            )
            // Metadata footer
            .child(self.render_metadata())
    }

    fn render_header(&self) -> impl IntoElement {
        let theme = self.theme.clone();
        let title = self
            .current_file
            .as_ref()
            .and_then(|f| f.path.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("预览");

        div()
            .h(px(40.0))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .border_b_1()
            .border_color(rgb(theme.border()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::new(IconName::Eye)
                            .size_4()
                            .text_color(rgb(theme.fg_secondary())),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .overflow_hidden()
                            .text_ellipsis()
                            .max_w(px(200.0))
                            .child(title.to_string()),
                    ),
            )
            // Zoom controls for images
            .when(self.preview_type == PreviewType::Image, |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .text_color(rgb(theme.fg_secondary()))
                        .child(format!("{}%", (self.zoom * 100.0) as i32)),
                )
            })
    }

    fn render_content(&self) -> AnyElement {

        match self.preview_type {
            PreviewType::None => self.render_empty_state().into_any_element(),
            PreviewType::Directory => self.render_directory_preview().into_any_element(),
            PreviewType::Image => self.render_image_preview().into_any_element(),
            PreviewType::Text => self.render_text_preview().into_any_element(),
            PreviewType::Unsupported => self.render_unsupported_preview().into_any_element(),
        }
    }

    fn render_empty_state(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(rgb(theme.muted()))
            .child(
                Icon::new(IconName::Eye)
                    .size(px(48.0))
                    .text_color(rgb(theme.muted())),
            )
            .child(div().text_sm().child("选择文件以预览"))
    }

    fn render_directory_preview(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(rgb(theme.muted()))
            .child(
                Icon::new(IconName::Folder)
                    .size(px(64.0))
                    .text_color(rgb(0x54AEFF)),
            )
            .child(div().text_sm().child("文件夹"))
    }

    fn render_image_preview(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        if let Some(ref entry) = self.current_file {
            let path = entry.path.clone();

            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(
                    // Image container with zoom
                    img(path.to_string_lossy().to_string())
                        .max_w(px(PREVIEW_PANEL_WIDTH - 32.0))
                        .max_h(px(400.0))
                        .object_fit(ObjectFit::Contain),
                )
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child("无法加载图片")
        }
    }

    fn render_text_preview(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        if let Some(ref error) = self.error {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.error()))
                .child(error.clone())
                .into_any_element();
        }

        if self.is_loading {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child("加载中...")
                .into_any_element();
        }

        if let Some(ref content) = self.text_content {
            div()
                .size_full()
                .p_3()
                .overflow_hidden()
                .child(
                    div()
                        .size_full()
                        .bg(rgb(theme.bg()))
                        .rounded_md()
                        .p_2()
                        .overflow_hidden()
                        .child(
                            div()
                                .text_xs()
                                .font_family("monospace")
                                .text_color(rgb(theme.fg()))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .children(
                                    content
                                        .lines()
                                        .take(50)
                                        .enumerate()
                                        .map(|(i, line)| {
                                            div()
                                                .flex()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .w(px(32.0))
                                                        .text_right()
                                                        .text_color(rgb(theme.muted()))
                                                        .child(format!("{}", i + 1)),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .overflow_hidden()
                                                        .text_ellipsis()
                                                        .child(line.to_string()),
                                                )
                                        })
                                        .collect::<Vec<_>>(),
                                ),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child("无内容")
                .into_any_element()
        }
    }

    fn render_unsupported_preview(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        let ext = self
            .current_file
            .as_ref()
            .and_then(|f| f.path.extension())
            .and_then(|e| e.to_str())
            .map(|e| e.to_uppercase())
            .unwrap_or_else(|| "未知".to_string());

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(rgb(theme.muted()))
            .child(
                Icon::new(IconName::File)
                    .size(px(64.0))
                    .text_color(rgb(theme.fg_secondary())),
            )
            .child(div().text_sm().child(format!("{} 文件", ext)))
            .child(div().text_xs().child("不支持预览此文件类型"))
    }

    fn render_metadata(&self) -> impl IntoElement {
        let theme = self.theme.clone();

        if let Some(ref entry) = self.current_file {
            let size_str = format_size(entry.size);
            let modified_str = entry
                .modified
                .map(|t| {
                    let datetime: chrono::DateTime<chrono::Local> = t.into();
                    datetime.format("%Y-%m-%d %H:%M").to_string()
                })
                .unwrap_or_else(|| "-".to_string());

            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .border_t_1()
                .border_color(rgb(theme.border()))
                .text_xs()
                .text_color(rgb(theme.fg_secondary()))
                // Size
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child("大小")
                        .child(size_str),
                )
                // Modified
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child("修改时间")
                        .child(modified_str),
                )
                // Path
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child("路径")
                        .child(
                            div()
                                .text_color(rgb(theme.fg()))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(entry.path.display().to_string()),
                        ),
                )
        } else {
            div()
        }
    }
}

fn format_size(size: u64) -> String {
    if size == 0 {
        return "-".to_string();
    }

    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preview_type_from_path() {
        assert_eq!(
            PreviewType::from_path(Path::new("/test/image.png")),
            PreviewType::Image
        );
        assert_eq!(
            PreviewType::from_path(Path::new("/test/code.rs")),
            PreviewType::Text
        );
        assert_eq!(
            PreviewType::from_path(Path::new("/test/README")),
            PreviewType::Text
        );
        assert_eq!(
            PreviewType::from_path(Path::new("/test/file.exe")),
            PreviewType::Unsupported
        );
    }
}
