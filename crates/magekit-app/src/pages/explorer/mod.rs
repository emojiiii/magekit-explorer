//! Explorer page - Main file browser interface

pub mod components;

use components::preview_panel::{PreviewPanel, PREVIEW_PANEL_WIDTH};
use gpui::prelude::*;
use gpui::*;
use gpui_component::v_virtual_list;
use gpui_component::{Icon, IconName, VirtualListScrollHandle};
use magekit_core::paths::AppPaths;
use magekit_core::{SortKey, ViewMode};
use magekit_fs::OperationQueue;
use magekit_search::FileTypeFilter;
use magekit_thumbnail::ThumbnailService;
use std::rc::Rc;
use std::sync::Arc;

use crate::state::{AppState, ExplorerState};
use crate::theme::{rgb, ThemeColors, ThemeMode};

const ROW_HEIGHT: f32 = 32.0;

pub struct ExplorerPage {
    state: ExplorerState,
    theme: ThemeColors,
    operation_queue: Arc<OperationQueue>,
    thumbnail_service: Arc<ThumbnailService>,
    focus_handle: FocusHandle,
    list_scroll_handle: VirtualListScrollHandle,
    grid_scroll_handle: VirtualListScrollHandle,
    // Preview panel
    preview_panel: PreviewPanel,
    show_preview: bool,
}

impl ExplorerPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let home = AppPaths::home_dir().unwrap_or_else(|| std::path::PathBuf::from("/"));
        let app_state = cx.global::<AppState>();
        let operation_queue = app_state.operation_queue.clone();
        let thumbnail_service = app_state.thumbnail_service.clone();
        let focus_handle = cx.focus_handle();
        let theme = ThemeColors::new(ThemeMode::Dark);

        let mut state = ExplorerState::new(home).with_queue(operation_queue.clone());
        state.load_directory();

        Self {
            state,
            theme: theme.clone(),
            operation_queue,
            thumbnail_service,
            focus_handle,
            list_scroll_handle: VirtualListScrollHandle::new(),
            grid_scroll_handle: VirtualListScrollHandle::new(),
            preview_panel: PreviewPanel::new(theme),
            show_preview: false,
        }
    }

    fn toggle_preview(&mut self, cx: &mut Context<Self>) {
        self.show_preview = !self.show_preview;
        cx.notify();
    }

    fn update_preview(&mut self) {
        if self.show_preview && !self.state.selected_indices.is_empty() {
            let index = self.state.selected_indices[0];
            if let Some(entry) = self.state.get_entry(index) {
                self.preview_panel.set_file(Some(entry.clone()));
            }
        } else if self.show_preview {
            self.preview_panel.set_file(None);
        }
    }

    fn toggle_view_mode(&mut self, cx: &mut Context<Self>) {
        self.state.view_mode = match self.state.view_mode {
            ViewMode::List => ViewMode::Grid,
            ViewMode::Grid => ViewMode::List,
        };
        cx.notify();
    }

    fn navigate_to(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        self.state.navigate_to(path);
        cx.notify();
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.state.go_back() {
            cx.notify();
        }
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.state.go_forward() {
            cx.notify();
        }
    }

    fn go_up(&mut self, cx: &mut Context<Self>) {
        if self.state.go_up() {
            cx.notify();
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.state.load_directory();
        cx.notify();
    }

    fn handle_key_event(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let cmd = ev.keystroke.modifiers.platform;
        let shift = ev.keystroke.modifiers.shift;

        match (cmd, shift, key) {
            // Navigation
            (true, false, "r") => self.refresh(cx),
            (true, false, "[") => self.go_back(cx),
            (true, false, "]") => self.go_forward(cx),
            (true, false, "up") => self.go_up(cx),
            (false, false, "backspace") => {
                // If filter is active, remove last character
                if !self.state.filter_query.is_empty() {
                    let mut query = self.state.filter_query.clone();
                    query.pop();
                    self.state.set_filter(query);
                    cx.notify();
                } else {
                    self.go_up(cx);
                }
            }

            // Clear filter with Escape
            (false, false, "escape") => {
                if !self.state.filter_query.is_empty() || self.state.filter_type.is_some() {
                    self.state.clear_filter();
                    cx.notify();
                }
            }

            // File operations
            (true, false, "c") => {
                self.state.copy_selected();
                tracing::info!("Copied {} items", self.state.selected_indices.len());
                cx.notify();
            }
            (true, false, "x") => {
                self.state.cut_selected();
                tracing::info!("Cut {} items", self.state.selected_indices.len());
                cx.notify();
            }
            (true, false, "v") => {
                if let Some(id) = self.state.paste() {
                    tracing::info!("Started paste operation: {}", id);
                }
                cx.notify();
            }
            (true, false, "a") => {
                self.state.select_all();
                cx.notify();
            }
            (false, false, "delete") => {
                if let Some(id) = self.state.trash_selected() {
                    tracing::info!("Started trash operation: {}", id);
                    self.refresh(cx);
                }
            }
            (true, false, "delete") => {
                if let Some(id) = self.state.delete_selected() {
                    tracing::info!("Started delete operation: {}", id);
                    self.refresh(cx);
                }
            }

            // Selection (use filtered_indices length)
            (false, false, "up") => {
                let filtered_len = self.state.filtered_indices.len();
                if !self.state.selected_indices.is_empty() {
                    let current = self.state.selected_indices[0];
                    if current > 0 {
                        self.state.select(current - 1, false);
                        self.update_preview();
                        cx.notify();
                    }
                } else if filtered_len > 0 {
                    self.state.select(0, false);
                    self.update_preview();
                    cx.notify();
                }
            }
            (false, false, "down") => {
                let filtered_len = self.state.filtered_indices.len();
                if !self.state.selected_indices.is_empty() {
                    let current = self.state.selected_indices[0];
                    if current < filtered_len - 1 {
                        self.state.select(current + 1, false);
                        self.update_preview();
                        cx.notify();
                    }
                } else if filtered_len > 0 {
                    self.state.select(0, false);
                    self.update_preview();
                    cx.notify();
                }
            }
            (false, false, "enter") => {
                if !self.state.selected_indices.is_empty() {
                    let index = self.state.selected_indices[0];
                    if let Some(entry) = self.state.get_entry(index) {
                        let path = entry.path.clone();
                        self.open_entry(path, cx);
                    }
                }
            }
            // Toggle preview panel with Cmd+P
            (true, false, "p") => {
                self.toggle_preview(cx);
                self.update_preview();
            }
            // Type characters for filtering (only single characters without modifiers)
            (false, false, key) if key.len() == 1 && key.chars().next().map(|c| c.is_alphanumeric() || c == '.' || c == '_' || c == '-').unwrap_or(false) => {
                let mut query = self.state.filter_query.clone();
                query.push_str(key);
                self.state.set_filter(query);
                cx.notify();
            }
            (false, false, "space") => {
                // If filter is active, add space to filter
                // Otherwise toggle preview
                if !self.state.filter_query.is_empty() {
                    let mut query = self.state.filter_query.clone();
                    query.push(' ');
                    self.state.set_filter(query);
                    cx.notify();
                } else {
                    self.toggle_preview(cx);
                    self.update_preview();
                }
            }
            _ => {}
        }
    }

    fn open_entry(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        if path.is_dir() {
            // Navigate into directory
            self.navigate_to(path, cx);
        } else {
            // Open file with default application
            if let Err(e) = magekit_fs::open_with_default_app(&path) {
                tracing::error!("Failed to open file {:?}: {}", path, e);
            }
        }
    }
}

impl Focusable for ExplorerPage {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ExplorerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.clone();
        let view_mode = self.state.view_mode;

        // Pre-render file list if in list mode
        let file_list_element = if view_mode == ViewMode::List {
            Some(self.render_file_list(window, cx).into_any_element())
        } else {
            None
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(self.theme.bg()))
            .text_color(rgb(self.theme.fg()))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _window, cx| {
                this.handle_key_event(ev, cx);
            }))
            // Header toolbar
            .child(
                div()
                    .h(px(48.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .px_4()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(self.theme.border()))
                    // Navigation buttons
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(self.nav_button(IconName::ArrowLeft, state.can_go_back(), cx.listener(|this, _, _, cx| {
                                this.go_back(cx);
                            })))
                            .child(self.nav_button(IconName::ArrowRight, state.can_go_forward(), cx.listener(|this, _, _, cx| {
                                this.go_forward(cx);
                            })))
                            .child(self.nav_button(IconName::ChevronUp, true, cx.listener(|this, _, _, cx| {
                                this.go_up(cx);
                            }))),
                    )
                    // Breadcrumb navigation
                    .child(self.render_breadcrumb(cx))
                    // Sort buttons
                    .child(self.render_sort_buttons(cx))
                    // Filter input
                    .child(self.render_filter_input(cx))
                    // View mode toggle
                    .child(self.action_button(
                        if self.state.view_mode == ViewMode::List {
                            IconName::Folder  // Use Folder icon for grid view
                        } else {
                            IconName::File  // Use File icon for list view
                        },
                        cx.listener(|this, _, _, cx| {
                            this.toggle_view_mode(cx);
                        })
                    ))
                    // Preview toggle button
                    .child(self.action_button(
                        IconName::Eye,
                        cx.listener(|this, _, _, cx| {
                            this.toggle_preview(cx);
                            this.update_preview();
                        })
                    ))
                    // Refresh button
                    .child(self.action_button(IconName::Loader, cx.listener(|this, _, _, cx| {
                        this.refresh(cx);
                    }))),
            )
            // Main content
            .child(
                div()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    // Sidebar
                    .child(
                        div()
                            .w(px(200.0))
                            .h_full()
                            .bg(rgb(self.theme.bg_secondary()))
                            .border_r_1()
                            .border_color(rgb(self.theme.border()))
                            .child(self.render_sidebar(cx)),
                    )
                    // File list or grid view
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .overflow_hidden()
                            .child(match view_mode {
                                ViewMode::List => file_list_element.unwrap_or_else(|| div().into_any_element()),
                                ViewMode::Grid => self.render_grid_view(cx).into_any_element(),
                            }),
                    )
                    // Preview panel (conditionally shown)
                    .when(self.show_preview, |el| {
                        el.child(self.preview_panel.render())
                    }),
            )
            // Status bar
            .child(
                div()
                    .h(px(28.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .px_3()
                    .border_t_1()
                    .border_color(rgb(self.theme.border()))
                    .bg(rgb(self.theme.bg_secondary()))
                    .text_xs()
                    .text_color(rgb(self.theme.fg_secondary()))
                    .child(format!("{} 项", state.visible_count())),
            )
    }
}

impl ExplorerPage {
    fn nav_button(
        &self,
        icon: IconName,
        enabled: bool,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .when(enabled, |el| {
                el.cursor_pointer()
                    .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                    .on_mouse_down(MouseButton::Left, on_click)
            })
            .when(!enabled, |el| el.text_color(rgb(self.theme.muted())))
            .child(
                Icon::new(icon)
                    .size_4()
                    .text_color(rgb(if enabled {
                        self.theme.fg()
                    } else {
                        self.theme.muted()
                    })),
            )
    }

    fn action_button(
        &self,
        icon: IconName,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .hover(|el| el.bg(rgb(self.theme.bg_hover())))
            .on_mouse_down(MouseButton::Left, on_click)
            .child(
                Icon::new(icon)
                    .size_4()
                    .text_color(rgb(self.theme.fg())),
            )
    }

    fn render_breadcrumb(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let path = self.state.cwd.clone();
        let mut components = Vec::new();
        let mut current = path.as_path();

        // Build path components from root to current
        while let Some(parent) = current.parent() {
            if let Some(name) = current.file_name() {
                components.push((
                    name.to_string_lossy().to_string(),
                    current.to_path_buf(),
                ));
            }
            current = parent;
        }

        // Add root
        components.push(("/".to_string(), std::path::PathBuf::from("/")));
        components.reverse();

        div()
            .flex_1()
            .flex()
            .items_center()
            .px_2()
            .py_1()
            .bg(rgb(self.theme.bg_secondary()))
            .rounded_md()
            .overflow_x_hidden()
            .children(
                components
                    .iter()
                    .enumerate()
                    .map(|(i, (name, path))| {
                        let path = path.clone();
                        let name = name.clone();

                        div()
                            .flex()
                            .items_center()
                            .child(
                                // Add separator if not first
                                div().when(i > 0, |el| {
                                    el.child(
                                        Icon::new(IconName::ChevronRight)
                                            .size_3()
                                            .text_color(rgb(self.theme.fg_secondary()))
                                            .mx_1(),
                                    )
                                }),
                            )
                            .child(
                                // Breadcrumb item
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .cursor_pointer()
                                    .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev: &MouseDownEvent, _window, cx| {
                                            this.navigate_to(path.clone(), cx);
                                        }),
                                    )
                                    .child(name),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
    }

    fn render_sort_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current_sort = self.state.sort.key;

        div()
            .flex()
            .gap_1()
            .child(self.sort_button("名称", SortKey::Name, current_sort == SortKey::Name, cx))
            .child(self.sort_button("类型", SortKey::Type, current_sort == SortKey::Type, cx))
            .child(self.sort_button("大小", SortKey::Size, current_sort == SortKey::Size, cx))
            .child(self.sort_button("修改时间", SortKey::Modified, current_sort == SortKey::Modified, cx))
    }

    fn sort_button(
        &self,
        label: &'static str,
        sort_key: SortKey,
        active: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .text_xs()
            .when(active, |el| {
                el.bg(rgb(self.theme.accent()))
                    .text_color(rgb(0xFFFFFF))
            })
            .when(!active, |el| {
                el.hover(|el| el.bg(rgb(self.theme.bg_hover())))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev: &MouseDownEvent, _window, cx| {
                    this.state.toggle_sort(sort_key);
                    cx.notify();
                }),
            )
            .child(label)
    }

    fn render_filter_input(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter_query = self.state.filter_query.clone();
        let has_filter = !filter_query.is_empty() || self.state.filter_type.is_some();
        let current_type = self.state.filter_type;

        div()
            .flex()
            .items_center()
            .gap_2()
            // Filter icon
            .child(
                Icon::new(IconName::Search)
                    .size_4()
                    .text_color(rgb(if has_filter {
                        self.theme.accent()
                    } else {
                        self.theme.fg_secondary()
                    })),
            )
            // Filter input display
            .child(
                div()
                    .w(px(120.0))
                    .px_2()
                    .py_1()
                    .bg(rgb(self.theme.bg_secondary()))
                    .rounded_md()
                    .text_xs()
                    .text_color(rgb(if filter_query.is_empty() {
                        self.theme.muted()
                    } else {
                        self.theme.fg()
                    }))
                    .child(if filter_query.is_empty() {
                        "过滤...".to_string()
                    } else {
                        filter_query
                    }),
            )
            // Type filter buttons
            .child(self.render_type_filter_buttons(current_type, cx))
            // Clear filter button (only show when filter is active)
            .when(has_filter, |el| {
                el.child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.state.clear_filter();
                            cx.notify();
                        }))
                        .child(
                            Icon::new(IconName::Close)
                                .size_3()
                                .text_color(rgb(self.theme.fg_secondary())),
                        ),
                )
            })
    }

    fn render_type_filter_buttons(&self, current: Option<FileTypeFilter>, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_1()
            .child(self.type_filter_button("📁", Some(FileTypeFilter::Directory), current, cx))
            .child(self.type_filter_button("🖼️", Some(FileTypeFilter::Image), current, cx))
            .child(self.type_filter_button("📄", Some(FileTypeFilter::Document), current, cx))
            .child(self.type_filter_button("💻", Some(FileTypeFilter::Code), current, cx))
    }

    fn type_filter_button(
        &self,
        label: &'static str,
        filter_type: Option<FileTypeFilter>,
        current: Option<FileTypeFilter>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = current == filter_type;

        div()
            .px_1()
            .py_0p5()
            .rounded_sm()
            .cursor_pointer()
            .text_xs()
            .when(active, |el| {
                el.bg(rgb(self.theme.accent()))
            })
            .when(!active, |el| {
                el.hover(|el| el.bg(rgb(self.theme.bg_hover())))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev: &MouseDownEvent, _window, cx| {
                    if this.state.filter_type == filter_type {
                        // Toggle off if already selected
                        this.state.set_type_filter(None);
                    } else {
                        this.state.set_type_filter(filter_type);
                    }
                    cx.notify();
                }),
            )
            .child(label)
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let favorites = vec![
            ("🏠 主目录", AppPaths::home_dir()),
            ("🖥️ 桌面", AppPaths::desktop_dir()),
            ("📥 下载", AppPaths::downloads_dir()),
            ("📄 文档", AppPaths::documents_dir()),
            ("🖼️ 图片", AppPaths::pictures_dir()),
            ("🎵 音乐", AppPaths::music_dir()),
            ("🎬 视频", AppPaths::videos_dir()),
        ];

        div()
            .size_full()
            .flex()
            .flex_col()
            .py_2()
            .child(
                div()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(rgb(self.theme.fg_secondary()))
                    .child("收藏夹"),
            )
            .children(favorites.into_iter().filter_map(|(label, path)| {
                path.map(|p| {
                    let path_clone = p.clone();
                    div()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                        .rounded_sm()
                        .mx_1()
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.navigate_to(path_clone.clone(), cx);
                        }))
                        .child(label)
                })
            }))
    }

    fn render_file_list(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filtered_indices = self.state.filtered_indices.clone();
        let theme = self.theme.clone();
        let count = filtered_indices.len();

        if count == 0 {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child(if self.state.entries.is_empty() {
                    "空文件夹"
                } else {
                    "没有匹配的文件"
                })
                .into_any_element();
        }

        // Calculate item sizes
        let item_sizes = Rc::new(
            (0..count)
                .map(|_| gpui::size(px(1000.), px(ROW_HEIGHT)))
                .collect::<Vec<_>>(),
        );

        // Header row
        let header = div()
            .h(px(ROW_HEIGHT))
            .w_full()
            .flex()
            .items_center()
            .px_3()
            .gap_2()
            .bg(rgb(theme.bg_secondary()))
            .border_b_1()
            .border_color(rgb(theme.border()))
            .text_xs()
            .text_color(rgb(theme.fg_secondary()))
            .child(div().w(px(24.0)))
            .child(div().flex_1().child("名称"))
            .child(div().w(px(80.0)).child("类型"))
            .child(div().w(px(80.0)).flex().justify_end().child("大小"))
            .child(div().w(px(120.0)).flex().justify_end().child("修改时间"));

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "file-list",
                    item_sizes,
                    move |view, visible_range, _window, cx| {
                        visible_range
                            .map(|ix| {
                                // Map virtual index to actual entry index
                                let entry_idx = view.state.filtered_indices[ix];
                                let entry = &view.state.entries[entry_idx];
                                let is_selected = view.state.selected_indices.contains(&ix);
                                let is_dir = entry.is_dir;
                                let name = entry
                                    .path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("Unknown")
                                    .to_string();
                                let path = entry.path.clone();
                                let theme = view.theme.clone();

                                // File type
                                let file_type = if is_dir {
                                    "文件夹".to_string()
                                } else {
                                    entry
                                        .path
                                        .extension()
                                        .and_then(|e| e.to_str())
                                        .map(|e| e.to_uppercase())
                                        .unwrap_or_else(|| "文件".to_string())
                                };

                                // File size
                                let size_str = if is_dir {
                                    "-".to_string()
                                } else {
                                    format_size(entry.size)
                                };

                                // Modified date
                                let modified_str = entry
                                    .modified
                                    .map(|t| {
                                        let datetime: chrono::DateTime<chrono::Local> = t.into();
                                        datetime.format("%Y/%m/%d").to_string()
                                    })
                                    .unwrap_or_else(|| "-".to_string());

                                // Icon
                                let icon = if is_dir {
                                    IconName::Folder
                                } else {
                                    IconName::File
                                };

                                let entity = cx.entity().clone();
                                let path_for_dblclick = path.clone();

                                div()
                                    .id(("file-row", ix))
                                    .h(px(ROW_HEIGHT))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .px_3()
                                    .gap_2()
                                    .when(is_selected, |el| {
                                        el.bg(rgb(theme.accent()))
                                            .text_color(rgb(0xFFFFFF))
                                    })
                                    .when(!is_selected, |el| {
                                        el.hover(|el| el.bg(rgb(theme.bg_hover())))
                                    })
                                    .when(ix % 2 == 1 && !is_selected, |el| {
                                        el.bg(rgb(theme.bg_secondary()))
                                    })
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, {
                                        let entity = entity.clone();
                                        move |ev, _window, cx| {
                                            if ev.click_count == 2 {
                                                // Double click - open file/folder
                                                entity.update(cx, |this, cx| {
                                                    this.open_entry(path_for_dblclick.clone(), cx);
                                                });
                                            } else {
                                                // Single click - select
                                                entity.update(cx, |this, cx| {
                                                    this.state.select(ix, ev.modifiers.shift);
                                                    cx.notify();
                                                });
                                            }
                                        }
                                    })
                                    // Icon
                                    .child(
                                        div()
                                            .w(px(24.0))
                                            .flex()
                                            .justify_center()
                                            .child(
                                                Icon::new(icon)
                                                    .size_4()
                                                    .text_color(rgb(if is_selected {
                                                        0xFFFFFF
                                                    } else if is_dir {
                                                        0x54AEFF
                                                    } else {
                                                        theme.fg()
                                                    })),
                                            ),
                                    )
                                    // Name
                                    .child(
                                        div()
                                            .flex_1()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .child(name),
                                    )
                                    // Type
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .text_xs()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.fg_secondary()
                                            }))
                                            .child(file_type),
                                    )
                                    // Size
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .flex()
                                            .justify_end()
                                            .text_xs()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.fg_secondary()
                                            }))
                                            .child(size_str),
                                    )
                                    // Modified
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .flex()
                                            .justify_end()
                                            .text_xs()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.fg_secondary()
                                            }))
                                            .child(modified_str),
                                    )
                            })
                            .collect()
                    },
                )
                .track_scroll(&self.list_scroll_handle)
                .flex_1(),
            )
            .into_any_element()
    }

    fn render_grid_view(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let filtered_count = self.state.filtered_indices.len();
        let theme = self.theme.clone();

        const GRID_ITEM_SIZE: f32 = 120.0;
        const GRID_GAP: f32 = 16.0;
        const ITEMS_PER_ROW: usize = 8; // Fixed items per row for virtualization
        const ROW_HEIGHT_GRID: f32 = GRID_ITEM_SIZE + GRID_GAP + 24.0; // Item + gap + text

        if filtered_count == 0 {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child(if self.state.entries.is_empty() {
                    "空文件夹"
                } else {
                    "没有匹配的文件"
                })
                .into_any_element();
        }

        // Calculate number of rows
        let row_count = (filtered_count + ITEMS_PER_ROW - 1) / ITEMS_PER_ROW;

        // Calculate row sizes
        let row_sizes = Rc::new(
            (0..row_count)
                .map(|_| gpui::size(px(1000.), px(ROW_HEIGHT_GRID)))
                .collect::<Vec<_>>(),
        );

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .p_4()
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "grid-view",
                    row_sizes,
                    move |view, visible_range, _window, cx| {
                        let filtered_len = view.state.filtered_indices.len();
                        visible_range
                            .map(|row_ix| {
                                let start_idx = row_ix * ITEMS_PER_ROW;
                                let end_idx = (start_idx + ITEMS_PER_ROW).min(filtered_len);
                                let theme = view.theme.clone();
                                let entity = cx.entity().clone();

                                div()
                                    .id(("grid-row", row_ix))
                                    .h(px(ROW_HEIGHT_GRID))
                                    .w_full()
                                    .flex()
                                    .gap(px(GRID_GAP))
                                    .children((start_idx..end_idx).map(|i| {
                                        // Map virtual index to actual entry index
                                        let entry_idx = view.state.filtered_indices[i];
                                        let entry = &view.state.entries[entry_idx];
                                        let is_selected = view.state.selected_indices.contains(&i);
                                        let is_dir = entry.is_dir;
                                        let name = entry
                                            .path
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("Unknown")
                                            .to_string();
                                        let path = entry.path.clone();
                                        let theme = theme.clone();
                                        let entity = entity.clone();
                                        let path_for_dblclick = path.clone();

                                        let icon = if is_dir {
                                            IconName::Folder
                                        } else {
                                            IconName::File
                                        };

                                        div()
                                            .id(("grid-item", i))
                                            .w(px(GRID_ITEM_SIZE))
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_2()
                                            .p_2()
                                            .rounded_md()
                                            .when(is_selected, |el| {
                                                el.bg(rgb(theme.accent())).text_color(rgb(0xFFFFFF))
                                            })
                                            .when(!is_selected, |el| {
                                                el.hover(|el| el.bg(rgb(theme.bg_hover())))
                                            })
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, {
                                                let entity = entity.clone();
                                                move |ev, _window, cx| {
                                                    if ev.click_count == 2 {
                                                        entity.update(cx, |this, cx| {
                                                            this.open_entry(path_for_dblclick.clone(), cx);
                                                        });
                                                    } else {
                                                        entity.update(cx, |this, cx| {
                                                            this.state.select(i, ev.modifiers.shift);
                                                            cx.notify();
                                                        });
                                                    }
                                                }
                                            })
                                            // Icon area
                                            .child(
                                                div()
                                                    .w(px(GRID_ITEM_SIZE - 16.0))
                                                    .h(px(GRID_ITEM_SIZE - 16.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .bg(rgb(theme.bg_secondary()))
                                                    .rounded_md()
                                                    .child(
                                                        Icon::new(icon)
                                                            .size(px(48.0))
                                                            .text_color(rgb(if is_selected {
                                                                0xFFFFFF
                                                            } else if is_dir {
                                                                0x54AEFF
                                                            } else {
                                                                theme.fg()
                                                            })),
                                                    ),
                                            )
                                            // File name
                                            .child(
                                                div()
                                                    .w_full()
                                                    .text_xs()
                                                    .text_center()
                                                    .overflow_hidden()
                                                    .text_ellipsis()
                                                    .child(name),
                                            )
                                    }))
                            })
                            .collect()
                    },
                )
                .track_scroll(&self.grid_scroll_handle)
                .flex_1(),
            )
            .into_any_element()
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
        format!("{:.1} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.1} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.1} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}
