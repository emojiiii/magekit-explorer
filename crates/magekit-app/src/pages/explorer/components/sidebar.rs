//! Sidebar component

use gpui::prelude::*;
use gpui::*;
use magekit_core::paths::AppPaths;
use std::sync::Arc;

pub struct Sidebar {
    on_navigate: Option<Arc<dyn Fn(std::path::PathBuf) + Send + Sync>>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self { on_navigate: None }
    }

    pub fn on_navigate<F>(mut self, callback: F) -> Self
    where
        F: Fn(std::path::PathBuf) + Send + Sync + 'static,
    {
        self.on_navigate = Some(Arc::new(callback));
        self
    }
}

impl IntoElement for Sidebar {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let favorites = vec![
            ("🏠 Home", AppPaths::home_dir()),
            ("🖥️ Desktop", AppPaths::desktop_dir()),
            ("📥 Downloads", AppPaths::downloads_dir()),
            ("📄 Documents", AppPaths::documents_dir()),
            ("🖼️ Pictures", AppPaths::pictures_dir()),
            ("🎵 Music", AppPaths::music_dir()),
            ("🎬 Videos", AppPaths::videos_dir()),
        ];

        let on_navigate = self.on_navigate.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .py_2()
            // Favorites section
            .child(
                div()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(rgb(0x808080))
                    .child("Favorites"),
            )
            .children(favorites.into_iter().filter_map(move |(label, path)| {
                path.map(|p| {
                    let path_clone = p.clone();
                    let on_navigate = on_navigate.clone();

                    div()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(|el| el.bg(rgb(0x3d3d3d)))
                        .rounded_sm()
                        .mx_1()
                        .on_mouse_down(MouseButton::Left, move |_, _, _| {
                            if let Some(ref callback) = on_navigate {
                                callback(path_clone.clone());
                            }
                        })
                        .child(label)
                })
            }))
    }
}
