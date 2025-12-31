//! Settings page - Application settings and preferences

use gpui::prelude::*;
use gpui::*;
use gpui_component::{button::Button, button::ButtonVariant, button::ButtonVariants, switch::Switch, Disableable, Icon, IconName};
use magekit_search::{IndexServiceConfig, IndexState};
use std::path::PathBuf;

use crate::theme::{rgb, ThemeColors, ThemeMode};

/// Settings section
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    General,
    Index,
    Appearance,
    About,
}

pub struct SettingsPage {
    theme: ThemeColors,
    focus_handle: FocusHandle,
    current_section: SettingsSection,
    // Index settings
    index_enabled: bool,
    index_roots: Vec<PathBuf>,
    index_state: IndexState,
    index_files_count: usize,
    is_building_index: bool,
}

impl SettingsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        // Load index config
        let config = IndexServiceConfig::default();

        Self {
            theme: ThemeColors::new(ThemeMode::Dark),
            focus_handle,
            current_section: SettingsSection::Index,
            index_enabled: config.enabled,
            index_roots: config.roots,
            index_state: IndexState::Disabled,
            index_files_count: 0,
            is_building_index: false,
        }
    }

    fn toggle_index(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.index_enabled = enabled;
        if enabled {
            self.index_state = IndexState::Idle;
        } else {
            self.index_state = IndexState::Disabled;
        }
        cx.notify();
    }

    fn add_index_root(&mut self, cx: &mut Context<Self>) {
        // For now, add home directory as example
        // In real implementation, this would open a file picker
        if let Some(home) = dirs::home_dir() {
            if !self.index_roots.contains(&home) {
                self.index_roots.push(home);
                cx.notify();
            }
        }
    }

    fn remove_index_root(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.index_roots.len() {
            self.index_roots.remove(index);
            cx.notify();
        }
    }

    fn start_indexing(&mut self, cx: &mut Context<Self>) {
        if self.index_roots.is_empty() {
            return;
        }

        self.is_building_index = true;
        self.index_state = IndexState::Building;
        cx.notify();

        // Simulate indexing completion after a delay
        // In real implementation, this would use IndexService
        cx.spawn(async |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(2))
                .await;

            this.update(&mut cx.clone(), |this, cx| {
                this.is_building_index = false;
                this.index_state = IndexState::Idle;
                this.index_files_count = 1234; // Simulated count
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn clear_index(&mut self, cx: &mut Context<Self>) {
        self.index_files_count = 0;
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let current = self.current_section;

        div()
            .w(px(200.0))
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(rgb(theme.border()))
            .bg(rgb(theme.bg_secondary()))
            .py_2()
            .child(self.render_sidebar_item("通用", SettingsSection::General, current, cx))
            .child(self.render_sidebar_item("索引", SettingsSection::Index, current, cx))
            .child(self.render_sidebar_item("外观", SettingsSection::Appearance, current, cx))
            .child(self.render_sidebar_item("关于", SettingsSection::About, current, cx))
    }

    fn render_sidebar_item(
        &self,
        label: &'static str,
        section: SettingsSection,
        current: SettingsSection,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = self.theme.clone();
        let is_selected = section == current;

        div()
            .px_4()
            .py_2()
            .cursor_pointer()
            .when(is_selected, |el| {
                el.bg(rgb(theme.accent()))
                    .text_color(rgb(0xFFFFFF))
            })
            .when(!is_selected, |el| {
                el.hover(|el| el.bg(rgb(theme.bg_hover())))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.current_section = section;
                cx.notify();
            }))
            .child(label)
    }

    fn render_content(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        match self.current_section {
            SettingsSection::General => self.render_general_settings(cx),
            SettingsSection::Index => self.render_index_settings(cx),
            SettingsSection::Appearance => self.render_appearance_settings(cx),
            SettingsSection::About => self.render_about_settings(cx),
        }
    }

    fn render_general_settings(&self, _cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.clone();

        div()
            .flex_1()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("通用设置"),
            )
            .child(
                div()
                    .text_color(rgb(theme.muted()))
                    .child("通用设置功能开发中..."),
            )
            .into_any_element()
    }

    fn render_index_settings(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.clone();
        let enabled = self.index_enabled;
        let roots = self.index_roots.clone();
        let state = self.index_state;
        let files_count = self.index_files_count;
        let is_building = self.is_building_index;

        div()
            .flex_1()
            .p_6()
            .flex()
            .flex_col()
            .gap_6()
            .overflow_hidden()
            // Title
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("索引设置"),
            )
            // Description
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(theme.fg_secondary()))
                    .child("索引功能可以加速重复搜索。启用后，系统会为指定目录建立索引，使搜索更快。"),
            )
            // Enable/Disable toggle
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .p_4()
                    .bg(rgb(theme.bg_secondary()))
                    .rounded_lg()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("启用索引"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(theme.muted()))
                                    .child("开启后将为选定目录建立搜索索引"),
                            ),
                    )
                    .child(
                        Switch::new("index-enabled")
                            .checked(enabled)
                            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                this.toggle_index(*checked, cx);
                            })),
                    ),
            )
            // Index status
            .when(enabled, |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_4()
                        .p_4()
                        .bg(rgb(theme.bg_secondary()))
                        .rounded_lg()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Icon::new(match state {
                                        IndexState::Disabled => IconName::CircleX,
                                        IndexState::Idle => IconName::CircleCheck,
                                        IndexState::Building => IconName::Loader,
                                        IndexState::Error => IconName::CircleX,
                                    })
                                    .size_5()
                                    .text_color(rgb(match state {
                                        IndexState::Disabled => theme.muted(),
                                        IndexState::Idle => 0x10B981, // green
                                        IndexState::Building => theme.accent(),
                                        IndexState::Error => theme.error(),
                                    })),
                                )
                                .child(match state {
                                    IndexState::Disabled => "索引已禁用",
                                    IndexState::Idle => "索引就绪",
                                    IndexState::Building => "正在建立索引...",
                                    IndexState::Error => "索引错误",
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_right()
                                .text_sm()
                                .text_color(rgb(theme.muted()))
                                .child(format!("已索引 {} 个文件", files_count)),
                        ),
                )
            })
            // Index roots section
            .when(enabled, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child("索引目录"),
                                )
                                .child(
                                    Button::new("add-root")
                                        .with_variant(ButtonVariant::Primary)
                                        .child("添加目录")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.add_index_root(cx);
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .children(roots.iter().enumerate().map(|(i, path)| {
                                    let theme = theme.clone();
                                    let path_str = path.display().to_string();

                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .p_3()
                                        .bg(rgb(theme.bg_secondary()))
                                        .rounded_md()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    Icon::new(IconName::Folder)
                                                        .size_4()
                                                        .text_color(rgb(theme.accent())),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .child(path_str),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .cursor_pointer()
                                                .p_1()
                                                .rounded_md()
                                                .hover(|el| el.bg(rgb(theme.bg_hover())))
                                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                                    this.remove_index_root(i, cx);
                                                }))
                                                .child(
                                                    Icon::new(IconName::Close)
                                                        .size_4()
                                                        .text_color(rgb(theme.muted())),
                                                ),
                                        )
                                }))
                                .when(roots.is_empty(), |el| {
                                    el.child(
                                        div()
                                            .p_4()
                                            .text_center()
                                            .text_sm()
                                            .text_color(rgb(theme.muted()))
                                            .bg(rgb(theme.bg_secondary()))
                                            .rounded_md()
                                            .child("尚未添加索引目录"),
                                    )
                                }),
                        ),
                )
            })
            // Action buttons
            .when(enabled, |el| {
                el.child(
                    div()
                        .flex()
                        .gap_3()
                        .child(
                            Button::new("build-index")
                                .with_variant(ButtonVariant::Primary)
                                .disabled(is_building || roots.is_empty())
                                .child(if is_building { "建立中..." } else { "重建索引" })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_indexing(cx);
                                })),
                        )
                        .child(
                            Button::new("clear-index")
                                .with_variant(ButtonVariant::Danger)
                                .disabled(is_building || files_count == 0)
                                .child("清除索引")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_index(cx);
                                })),
                        ),
                )
            })
            .into_any_element()
    }

    fn render_appearance_settings(&self, _cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.clone();

        div()
            .flex_1()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("外观设置"),
            )
            .child(
                div()
                    .text_color(rgb(theme.muted()))
                    .child("外观设置功能开发中..."),
            )
            .into_any_element()
    }

    fn render_about_settings(&self, _cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.clone();

        div()
            .flex_1()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("关于 MageKit Explorer"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .child("版本: 0.1.0"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(theme.muted()))
                            .child("一个现代化的文件管理器，使用 Rust 和 GPUI 构建。"),
                    ),
            )
            .into_any_element()
    }
}

impl Focusable for SettingsPage {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();

        div()
            .size_full()
            .flex()
            .bg(rgb(theme.bg()))
            .text_color(rgb(theme.fg()))
            .track_focus(&self.focus_handle)
            .child(self.render_sidebar(cx))
            .child(self.render_content(cx))
    }
}
