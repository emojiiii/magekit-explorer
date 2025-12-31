//! Plugins page - Plugin management

use gpui::prelude::*;
use gpui::*;
use crate::theme::{rgb, ThemeColors, ThemeMode};

pub struct PluginsPage {
    theme: ThemeColors,
}

impl PluginsPage {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            theme: ThemeColors::new(ThemeMode::Dark),
        }
    }
}

impl Render for PluginsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(self.theme.bg()))
            .text_color(rgb(self.theme.fg()))
            .child("插件管理 - 开发中")
    }
}
