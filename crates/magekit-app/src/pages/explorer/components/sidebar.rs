//! Sidebar component

use gpui::prelude::*;
use gpui::*;
use gpui_component::theme::ThemeMode;
use gpui_component::{v_flex, Icon, IconName};
use magekit_core::paths::AppPaths;
use std::sync::Arc;

use crate::theme::{rgb, ThemeColors};

pub struct Sidebar {
    on_navigate: Option<Arc<dyn Fn(std::path::PathBuf, &mut Window, &mut App) + Send + Sync>>,
    theme_mode: ThemeMode,
    sidebar_expanded: bool,
}

impl Sidebar {
    pub fn new(theme_mode: ThemeMode, sidebar_expanded: bool) -> Self {
        Self { on_navigate: None, theme_mode, sidebar_expanded }
    }

    pub fn on_navigate<F>(mut self, callback: F) -> Self
    where
        F: Fn(std::path::PathBuf, &mut Window, &mut App) + Send + Sync + 'static,
    {
        self.on_navigate = Some(Arc::new(callback));
        self
    }
}

impl IntoElement for Sidebar {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let favorites = vec![
            ("home", "Home", AppPaths::home_dir(), IconName::Folder),
            ("desktop", "Desktop", AppPaths::desktop_dir(), IconName::Folder),
            ("downloads", "Downloads", AppPaths::downloads_dir(), IconName::Folder),
            ("documents", "Documents", AppPaths::documents_dir(), IconName::Folder),
            ("pictures", "Pictures", AppPaths::pictures_dir(), IconName::Folder),
            ("music", "Music", AppPaths::music_dir(), IconName::Folder),
            ("videos", "Videos", AppPaths::videos_dir(), IconName::Folder),
        ];

        let on_navigate = self.on_navigate.clone();
        let expanded = self.sidebar_expanded;
        let theme_mode = self.theme_mode;

        v_flex()
            .size_full()
            .child(
                v_flex()
                    .w_full()
                    .py_2()
                    .gap_1()
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .text_xs()
                            .text_color(rgb(0x71717A))
                            .child(if expanded { "Favorites" } else { "" }),
                    )
                    .children(favorites.into_iter().filter_map(move |(id, label, path, icon)| {
                        path.map(|p| {
                            let path_clone = p.clone();
                            let on_navigate = on_navigate.clone();
                            let theme = ThemeColors::new(theme_mode);

                            div()
                                .id(id)
                                .w_full()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .cursor_pointer()
                                .hover(|el| el.bg(rgb(theme.bg_hover())))
                                .text_color(rgb(theme.fg()))
                                .on_click(move |_, window, cx| {
                                    if let Some(ref callback) = on_navigate {
                                        callback(path_clone.clone(), window, cx);
                                    }
                                })
                                .child(Icon::new(icon).size_4())
                                .child(if expanded { label } else { "" })
                        })
                    }))
            )
            .into_element()
    }
}
