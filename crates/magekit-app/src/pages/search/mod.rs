//! Search page - Full-text and file name search

pub mod components;

use gpui::prelude::*;
use gpui::*;
use gpui_component::{v_virtual_list, Icon, IconName, VirtualListScrollHandle};
use magekit_search::{SearchResult, SearchOptions, search_stream, SearchHandle, is_ripgrep_available};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::theme::{rgb, ThemeColors, ThemeMode};

const ROW_HEIGHT: f32 = 28.0;

/// Search state
#[derive(Clone)]
pub struct SearchState {
    /// Current search query
    pub query: String,
    /// Search root directory
    pub root: PathBuf,
    /// Search results
    pub results: Vec<SearchResult>,
    /// Is search in progress
    pub is_searching: bool,
    /// Error message if any
    pub error: Option<String>,
    /// Selected result index
    pub selected_index: Option<usize>,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            root: dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")),
            results: Vec::new(),
            is_searching: false,
            error: None,
            selected_index: None,
        }
    }
}

pub struct SearchPage {
    theme: ThemeColors,
    state: SearchState,
    focus_handle: FocusHandle,
    scroll_handle: VirtualListScrollHandle,
    search_handle: Option<Arc<SearchHandle>>,
    result_rx: Option<mpsc::Receiver<SearchResult>>,
}

impl SearchPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        // Check if ripgrep is available
        let error = if !is_ripgrep_available() {
            Some("ripgrep (rg) 未安装。请安装 ripgrep 以使用搜索功能。".to_string())
        } else {
            None
        };

        Self {
            theme: ThemeColors::new(ThemeMode::Dark),
            state: SearchState {
                error,
                ..Default::default()
            },
            focus_handle,
            scroll_handle: VirtualListScrollHandle::new(),
            search_handle: None,
            result_rx: None,
        }
    }

    fn start_search(&mut self, cx: &mut Context<Self>) {
        if self.state.query.is_empty() {
            return;
        }

        // Cancel previous search
        if let Some(handle) = self.search_handle.take() {
            tokio::spawn(async move {
                handle.cancel().await;
            });
        }

        self.state.results.clear();
        self.state.is_searching = true;
        self.state.error = None;
        self.state.selected_index = None;

        let options = SearchOptions {
            pattern: self.state.query.clone(),
            root: self.state.root.clone(),
            ignore_case: true,
            hidden: false,
            follow_symlinks: false,
            file_type: None,
            glob: None,
            max_results: Some(500),
        };

        let (rx, handle) = search_stream(options);
        self.search_handle = Some(Arc::new(handle));
        self.result_rx = Some(rx);

        // Start polling for results
        cx.spawn(async |this: WeakEntity<SearchPage>, cx: &mut AsyncApp| {
            loop {
                // Sleep first to avoid busy loop
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;

                // Then update - borrow cx only during update
                let should_continue = this.update(cx, |this, cx| {
                    if let Some(ref mut rx) = this.result_rx {
                        match rx.try_recv() {
                            Ok(result) => {
                                this.state.results.push(result);
                                cx.notify();
                                true
                            }
                            Err(mpsc::error::TryRecvError::Empty) => true,
                            Err(mpsc::error::TryRecvError::Disconnected) => {
                                this.state.is_searching = false;
                                this.result_rx = None;
                                cx.notify();
                                false
                            }
                        }
                    } else {
                        false
                    }
                }).unwrap_or(false);

                if !should_continue {
                    break;
                }
            }
        }).detach();

        cx.notify();
    }

    fn cancel_search(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.search_handle.take() {
            tokio::spawn(async move {
                handle.cancel().await;
            });
        }
        self.state.is_searching = false;
        self.result_rx = None;
        cx.notify();
    }

    fn open_result(&mut self, index: usize, _cx: &mut Context<Self>) {
        if let Some(result) = self.state.results.get(index) {
            // Open file with default application
            if let Err(e) = open::that(&result.path) {
                tracing::error!("Failed to open file {:?}: {}", result.path, e);
            }
        }
    }

    fn select_result(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.state.results.len() {
            self.state.selected_index = Some(index);
            cx.notify();
        }
    }

    fn handle_key_event(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();

        match key {
            "escape" => {
                if self.state.is_searching {
                    self.cancel_search(cx);
                }
            }
            "up" => {
                if let Some(idx) = self.state.selected_index {
                    if idx > 0 {
                        self.select_result(idx - 1, cx);
                    }
                } else if !self.state.results.is_empty() {
                    self.select_result(0, cx);
                }
            }
            "down" => {
                if let Some(idx) = self.state.selected_index {
                    if idx < self.state.results.len() - 1 {
                        self.select_result(idx + 1, cx);
                    }
                } else if !self.state.results.is_empty() {
                    self.select_result(0, cx);
                }
            }
            "enter" => {
                if let Some(idx) = self.state.selected_index {
                    self.open_result(idx, cx);
                }
            }
            _ => {}
        }
    }
}

impl Focusable for SearchPage {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SearchPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let state = self.state.clone();
        let count = state.results.len();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg()))
            .text_color(rgb(theme.fg()))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _window, cx| {
                this.handle_key_event(ev, cx);
            }))
            // Search header
            .child(
                div()
                    .h(px(60.0))
                    .w_full()
                    .flex()
                    .flex_col()
                    .px_4()
                    .py_2()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(theme.border()))
                    // Search input row
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            // Search icon
                            .child(
                                Icon::new(IconName::Search)
                                    .size_4()
                                    .text_color(rgb(theme.fg_secondary())),
                            )
                            // Search input (simplified - just show query)
                            .child(
                                div()
                                    .flex_1()
                                    .px_2()
                                    .py_1()
                                    .bg(rgb(theme.bg_secondary()))
                                    .rounded_md()
                                    .child(if state.query.is_empty() {
                                        "输入搜索内容...".to_string()
                                    } else {
                                        state.query.clone()
                                    })
                                    .text_color(rgb(if state.query.is_empty() {
                                        theme.muted()
                                    } else {
                                        theme.fg()
                                    })),
                            )
                            // Search/Cancel button
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .bg(rgb(if state.is_searching {
                                        theme.error()
                                    } else {
                                        theme.accent()
                                    }))
                                    .text_color(rgb(0xFFFFFF))
                                    .hover(|el| el.opacity(0.9))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        if this.state.is_searching {
                                            this.cancel_search(cx);
                                        } else {
                                            this.start_search(cx);
                                        }
                                    }))
                                    .child(if state.is_searching { "取消" } else { "搜索" }),
                            ),
                    )
                    // Status row
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .text_color(rgb(theme.fg_secondary()))
                            .child(format!("搜索目录: {}", state.root.display()))
                            .when(state.is_searching, |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(Icon::new(IconName::Loader).size_3())
                                        .child("搜索中..."),
                                )
                            })
                            .when(!state.is_searching && !state.results.is_empty(), |el| {
                                el.child(format!("找到 {} 个结果", count))
                            }),
                    ),
            )
            // Error message
            .when(state.error.is_some(), |el| {
                el.child(
                    div()
                        .w_full()
                        .px_4()
                        .py_2()
                        .bg(rgb(theme.error_bg()))
                        .text_color(rgb(theme.error()))
                        .text_sm()
                        .child(state.error.clone().unwrap_or_default()),
                )
            })
            // Results list
            .child(self.render_results(cx))
    }
}

impl SearchPage {
    fn render_results(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let count = self.state.results.len();

        if count == 0 {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme.muted()))
                .child(if self.state.is_searching {
                    "正在搜索..."
                } else if self.state.query.is_empty() {
                    "输入关键词开始搜索"
                } else {
                    "没有找到结果"
                })
                .into_any_element();
        }

        // Calculate item sizes
        let item_sizes = Rc::new(
            (0..count)
                .map(|_| gpui::size(px(1000.), px(ROW_HEIGHT)))
                .collect::<Vec<_>>(),
        );

        div()
            .flex_1()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "search-results",
                    item_sizes,
                    move |view, visible_range, _window, cx| {
                        visible_range
                            .map(|ix| {
                                let result = &view.state.results[ix];
                                let is_selected = view.state.selected_index == Some(ix);
                                let theme = view.theme.clone();
                                let entity = cx.entity().clone();

                                let path_str = result.path.display().to_string();
                                let line_num = result.line_number;
                                let line_content = result.line_content.clone();

                                div()
                                    .id(("search-result", ix))
                                    .h(px(ROW_HEIGHT))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .px_4()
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
                                                entity.update(cx, |this, cx| {
                                                    this.open_result(ix, cx);
                                                });
                                            } else {
                                                entity.update(cx, |this, cx| {
                                                    this.select_result(ix, cx);
                                                });
                                            }
                                        }
                                    })
                                    // File icon
                                    .child(
                                        Icon::new(IconName::File)
                                            .size_4()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.fg_secondary()
                                            })),
                                    )
                                    // File path
                                    .child(
                                        div()
                                            .w(px(300.0))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_xs()
                                            .child(path_str),
                                    )
                                    // Line number
                                    .child(
                                        div()
                                            .w(px(50.0))
                                            .text_xs()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.muted()
                                            }))
                                            .child(format!(":{}", line_num)),
                                    )
                                    // Line content
                                    .child(
                                        div()
                                            .flex_1()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_xs()
                                            .text_color(rgb(if is_selected {
                                                0xFFFFFF
                                            } else {
                                                theme.fg_secondary()
                                            }))
                                            .child(line_content),
                                    )
                            })
                            .collect()
                    },
                )
                .track_scroll(&self.scroll_handle)
                .flex_1(),
            )
            .into_any_element()
    }
}
