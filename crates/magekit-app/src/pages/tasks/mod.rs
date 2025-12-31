//! Tasks page - File operation task management

pub mod components;

use gpui::prelude::*;
use gpui::*;
use crate::theme::{rgb, ThemeColors, ThemeMode};

pub struct TasksPage {
    theme: ThemeColors,
}

impl TasksPage {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            theme: ThemeColors::new(ThemeMode::Dark),
        }
    }
}

impl Render for TasksPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(self.theme.bg()))
            .text_color(rgb(self.theme.fg()))
            .child("任务中心 - 开发中")
    }
}
