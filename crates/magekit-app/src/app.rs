//! Main application component with navigation and routing

use gpui::prelude::*;
use gpui::*;
use gpui_component::{Icon, IconName};
use gpui_component::theme::ThemeMode;

use crate::pages::{ExplorerPage, PageKind, PluginsPage, SearchPage, SettingsPage, TasksPage};
use crate::state::AppState;
use crate::theme::{rgb, ThemeColors};

/// Root view of the application
pub struct RootView {
    current_page: PageKind,
    focus_handle: FocusHandle,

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

        Self {
            current_page: PageKind::Explorer,
            focus_handle,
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
        let theme_mode = cx.global::<AppState>().theme_mode;
        let expanded = cx.global::<AppState>().sidebar_expanded;
        let theme = ThemeColors::new(theme_mode);

        div()
            .w(px(64.0))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(rgb(theme.toolbar_bg()))
            .border_r_1()
            .border_color(rgb(theme.toolbar_border()))
            .py_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .w_full()
                    .children(
                        PageKind::all()
                            .into_iter()
                            .filter(|p| *p != PageKind::Settings)
                            .map(|page| {
                                let is_active = active_page == page;
                                self.render_nav_button(
                                    page.label(),
                                    page.icon_name(),
                                    is_active,
                                    cx,
                                    move |view, cx| {
                                        view.navigate_to(page, cx);
                                    },
                                )
                            }),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .w_full()
                    .pb_4()
                    .child(self.render_nav_button(
                        "Settings",
                        IconName::Settings,
                        active_page == PageKind::Settings,
                        cx,
                        |view, cx| {
                            view.navigate_to(PageKind::Settings, cx);
                        },
                    ))
                    .child(self.render_nav_button(
                        "Theme",
                        match theme_mode {
                            ThemeMode::Dark => IconName::Moon,
                            ThemeMode::Light => IconName::Sun,
                        },
                        false,
                        cx,
                        |_, cx| {
                            cx.update_global::<AppState, _>(|state, _| state.toggle_theme());
                        },
                    ))
                    .child(self.render_nav_button(
                        "Collapse",
                        if expanded {
                            IconName::PanelLeftClose
                        } else {
                            IconName::PanelLeftOpen
                        },
                        false,
                        cx,
                        |_, cx| {
                            cx.update_global::<AppState, _>(|state, _| state.toggle_sidebar());
                        },
                    )),
            )
    }

    fn render_nav_button(
        &self,
        _label: &str,
        icon: IconName,
        active: bool,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static + Copy,
    ) -> impl IntoElement {
        let theme = ThemeColors::new(cx.global::<AppState>().theme_mode);

        div()
            .w(px(48.0))
            .h(px(48.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.0))
            .cursor_pointer()
            .when(active, |this| this.bg(rgb(theme.toolbar_active_bg())))
            .when(!active, |this| {
                this.hover(|s| s.bg(rgb(theme.toolbar_hover())))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(move |view, _, _, cx| {
                action(view, cx);
            }))
            .child(
                Icon::new(icon)
                    .size_5()
                    .text_color(rgb(if active {
                        theme.accent()
                    } else {
                        theme.toolbar_text()
                    })),
            )
    }

    fn render_unified_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeColors::new(cx.global::<AppState>().theme_mode);
        const TOOLBAR_HEIGHT: Pixels = px(36.0);

        div()
            .flex()
            .items_center()
            .h(TOOLBAR_HEIGHT)
            .bg(rgb(theme.bg()))
            .border_b_1()
            .border_color(rgb(theme.border()))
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
                    .hover(|el| el.bg(rgb(theme.bg_hover())))
                    .child(
                        Icon::new(IconName::CircleUser)
                            .size_4()
                            .text_color(rgb(theme.fg_secondary())),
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
        let theme = ThemeColors::new(cx.global::<crate::state::AppState>().theme_mode);

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg()))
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
                            ),
                    ),
            )
    }
}
