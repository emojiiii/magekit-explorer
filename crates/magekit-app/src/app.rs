//! Main application component with navigation and routing

use gpui::prelude::*;
use gpui::*;
use gpui_component::{Icon, IconName};

use crate::pages::{ExplorerPage, PageKind, PluginsPage, SearchPage, SettingsPage, TasksPage};
use crate::theme::{rgb, ThemeColors, ThemeMode};

/// Root view of the application
pub struct RootView {
    current_page: PageKind,
    theme: ThemeColors,
    focus_handle: FocusHandle,
    show_task_center: bool,

    // Page instances
    explorer: Entity<ExplorerPage>,
    search: Entity<SearchPage>,
    tasks: Entity<TasksPage>,
    plugins: Entity<PluginsPage>,
    settings: Entity<SettingsPage>,
}

impl RootView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let theme = ThemeColors::new(ThemeMode::Dark);

        Self {
            current_page: PageKind::Explorer,
            theme,
            focus_handle,
            show_task_center: false,
            explorer: cx.new(|cx| ExplorerPage::new(cx)),
            search: cx.new(|cx| SearchPage::new(cx)),
            tasks: cx.new(|cx| TasksPage::new(cx)),
            plugins: cx.new(|cx| PluginsPage::new(cx)),
            settings: cx.new(|cx| SettingsPage::new(cx)),
        }
    }

    pub fn navigate_to(&mut self, page: PageKind, cx: &mut Context<Self>) {
        if self.current_page != page {
            self.current_page = page;
            cx.notify();
        }
    }

    pub fn toggle_task_center(&mut self, cx: &mut Context<Self>) {
        self.show_task_center = !self.show_task_center;
        cx.notify();
    }

    fn render_active_page(&self, _window: &mut Window, _cx: &mut Context<Self>) -> AnyElement {
        match self.current_page {
            PageKind::Explorer => self.explorer.clone().into_any_element(),
            PageKind::Search => self.search.clone().into_any_element(),
            PageKind::Tasks => self.tasks.clone().into_any_element(),
            PageKind::Plugins => self.plugins.clone().into_any_element(),
            PageKind::Settings => self.settings.clone().into_any_element(),
        }
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_page = self.current_page;

        div()
            .w(px(64.0))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(rgb(self.theme.toolbar_bg()))
            .border_r_1()
            .border_color(rgb(self.theme.toolbar_border()))
            .py(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .children(PageKind::all().into_iter().map(|page| {
                        let is_active = active_page == page;
                        self.navigation_button(page, is_active, cx)
                    })),
            )
    }

    fn navigation_button(
        &self,
        page: PageKind,
        active: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(("nav-btn", page as usize))
            .w(px(48.0))
            .h(px(48.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.0))
            .cursor_pointer()
            .when(active, |this| {
                this.bg(rgb(self.theme.toolbar_active_bg())).shadow_sm()
            })
            .when(!active, |this| {
                this.hover(|style| style.bg(rgb(self.theme.toolbar_hover())))
            })
            .on_click(cx.listener(move |view, _event, _window, cx| {
                view.navigate_to(page, cx);
            }))
            .child(
                Icon::new(page.icon_name())
                    .size_4()
                    .text_color(rgb(if active {
                        self.theme.accent()
                    } else {
                        self.theme.toolbar_text()
                    })),
            )
    }

    fn render_unified_toolbar(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        const TOOLBAR_HEIGHT: Pixels = px(36.0);

        div()
            .flex()
            .items_center()
            .h(TOOLBAR_HEIGHT)
            .bg(rgb(self.theme.bg()))
            .border_b_1()
            .border_color(rgb(self.theme.border()))
            // Drag region for window movement
            .child(
                div()
                    .id("unified-toolbar-drag-region")
                    .flex_1()
                    .h_full(),
            )
            // Account button (placeholder)
            .child(
                div()
                    .px_2()
                    .py_1()
                    .mr_2()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                    .child(
                        Icon::new(IconName::CircleUser)
                            .size_4()
                            .text_color(rgb(self.theme.fg_secondary())),
                    ),
            )
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app_state = cx.global::<crate::state::AppState>();
        let operation_queue = app_state.operation_queue.clone();

        div()
            .h(px(28.0))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px(px(8.0))
            .bg(rgb(self.theme.bg_secondary()))
            .border_t_1()
            .border_color(rgb(self.theme.border()))
            .text_xs()
            .text_color(rgb(self.theme.fg_secondary()))
            .child("MageKit Explorer")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(crate::pages::tasks::components::TaskIndicator::new(
                        operation_queue.clone(),
                    ))
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .hover(|el| el.bg(rgb(self.theme.bg_hover())))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.toggle_task_center(cx);
                            }))
                            .child(if self.show_task_center { "▼" } else { "▲" }),
                    ),
            )
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_state = cx.global::<crate::state::AppState>();
        let operation_queue = app_state.operation_queue.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(self.theme.bg()))
            .relative()
            .track_focus(&self.focus_handle)
            // Unified toolbar
            .child(self.render_unified_toolbar(cx))
            // Main content area
            .child(
                div()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    // Left navigation
                    .child(self.render_navigation(cx))
                    // Active page content
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .child(self.render_active_page(window, cx)),
                            )
                            // Task Center panel (when visible)
                            .when(self.show_task_center, |el| {
                                el.child(cx.new(|_cx| {
                                    crate::pages::tasks::components::TaskCenter::new(
                                        operation_queue.clone(),
                                    )
                                }))
                            }),
                    ),
            )
            // Footer
            .child(self.render_footer(cx))
    }
}
