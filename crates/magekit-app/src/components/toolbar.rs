//! Toolbar component

use gpui::*;

pub struct Toolbar;

impl Toolbar {
    pub fn new() -> Self {
        Self
    }
}

impl IntoElement for Toolbar {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        div()
            .h(px(52.0))
            .w_full()
            .bg(rgb(0x2d2d2d))
            .border_b_1()
            .border_color(rgb(0x3d3d3d))
            .flex()
            .items_center()
            .px_4()
    }
}
