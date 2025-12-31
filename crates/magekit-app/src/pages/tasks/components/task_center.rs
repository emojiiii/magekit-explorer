//! Task Center UI component for displaying file operation progress

use gpui::prelude::*;
use gpui::*;
use magekit_fs::{OperationQueue, OperationState, OperationStatus};
use std::sync::Arc;

/// Task Center panel showing active and recent file operations
pub struct TaskCenter {
    queue: Arc<OperationQueue>,
    expanded: bool,
}

impl TaskCenter {
    pub fn new(queue: Arc<OperationQueue>) -> Self {
        Self {
            queue,
            expanded: true,
        }
    }

    pub fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
    }

    fn render_operation(&self, status: &OperationStatus, _cx: &mut Context<Self>) -> impl IntoElement {
        let progress = status.progress;
        let state = status.state;
        let message = status.message.clone();
        let description = status.operation.description();
        let id = status.id;

        let state_color = match state {
            OperationState::Pending => rgb(0x808080),
            OperationState::Running => rgb(0x4fc3f7),
            OperationState::Completed => rgb(0x81c784),
            OperationState::Failed => rgb(0xe57373),
            OperationState::Cancelled => rgb(0xffb74d),
        };

        let state_icon = match state {
            OperationState::Pending => "⏳",
            OperationState::Running => "⚙️",
            OperationState::Completed => "✓",
            OperationState::Failed => "✗",
            OperationState::Cancelled => "⊘",
        };

        let can_cancel = state == OperationState::Running || state == OperationState::Pending;
        let queue = self.queue.clone();

        div()
            .w_full()
            .px_3()
            .py_2()
            .flex()
            .flex_col()
            .gap_1()
            .border_b_1()
            .border_color(rgb(0x3d3d3d))
            // Header row
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().text_color(state_color).child(state_icon))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(description),
                    )
                    .when(can_cancel, |el| {
                        el.child(
                            div()
                                .px_2()
                                .py_px()
                                .rounded_sm()
                                .text_xs()
                                .text_color(rgb(0xe57373))
                                .cursor_pointer()
                                .hover(|el| el.bg(rgb(0x3d3d3d)))
                                .on_mouse_down(MouseButton::Left, move |_, _, _| {
                                    queue.cancel(id);
                                })
                                .child("Cancel"),
                        )
                    }),
            )
            // Progress bar (only for running operations)
            .when(state == OperationState::Running, |el| {
                el.child(
                    div()
                        .h(px(4.0))
                        .w_full()
                        .bg(rgb(0x3d3d3d))
                        .rounded_sm()
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(progress))
                                .bg(rgb(0x4fc3f7))
                                .rounded_sm(),
                        ),
                )
            })
            // Message row
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x808080))
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(message),
            )
    }
}

impl Render for TaskCenter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.queue.get_active();
        let completed = self.queue.get_completed();
        let total_active = active.len();
        let total_completed = completed.len();

        // If no operations, show minimal state
        if total_active == 0 && total_completed == 0 {
            return div()
                .w_full()
                .h(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(0x606060))
                .child("No active operations")
                .into_any_element();
        }

        let expanded = self.expanded;

        div()
            .w_full()
            .flex()
            .flex_col()
            .bg(rgb(0x252525))
            .border_t_1()
            .border_color(rgb(0x3d3d3d))
            // Header
            .child(
                div()
                    .h(px(32.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .px_3()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|el| el.bg(rgb(0x2d2d2d)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.toggle_expanded();
                        cx.notify();
                    }))
                    .child(div().text_xs().child(if expanded { "▼" } else { "▶" }))
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Tasks"),
                    )
                    .when(total_active > 0, |el| {
                        el.child(
                            div()
                                .px_2()
                                .py_px()
                                .bg(rgb(0x4fc3f7))
                                .text_color(rgb(0x1e1e1e))
                                .rounded_full()
                                .text_xs()
                                .child(format!("{}", total_active)),
                        )
                    })
                    .when(total_completed > 0, |el| {
                        let queue = self.queue.clone();
                        el.child(
                            div()
                                .px_2()
                                .py_px()
                                .text_xs()
                                .text_color(rgb(0x808080))
                                .cursor_pointer()
                                .hover(|el| el.text_color(rgb(0xe0e0e0)))
                                .on_mouse_down(MouseButton::Left, move |_, _, _| {
                                    queue.clear_completed();
                                })
                                .child("Clear"),
                        )
                    }),
            )
            // Content (when expanded)
            .when(expanded, |el| {
                el.child(
                    div()
                        .id("task-center-scroll")
                        .max_h(px(200.0))
                        .overflow_scroll()
                        .flex()
                        .flex_col()
                        // Active operations first
                        .children(active.iter().map(|status| self.render_operation(status, cx)))
                        // Then completed operations
                        .children(
                            completed
                                .iter()
                                .take(5)
                                .map(|status| self.render_operation(status, cx)),
                        ),
                )
            })
            .into_any_element()
    }
}

/// Compact task indicator for the status bar
pub struct TaskIndicator {
    queue: Arc<OperationQueue>,
}

impl TaskIndicator {
    pub fn new(queue: Arc<OperationQueue>) -> Self {
        Self { queue }
    }
}

impl IntoElement for TaskIndicator {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let active = self.queue.get_active();
        let count = active.len();

        if count == 0 {
            return div();
        }

        // Calculate overall progress
        let total_progress: f32 = active.iter().map(|s| s.progress).sum();
        let avg_progress = if count > 0 {
            total_progress / count as f32
        } else {
            0.0
        };

        div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .child(
                div()
                    .w(px(60.0))
                    .h(px(4.0))
                    .bg(rgb(0x3d3d3d))
                    .rounded_sm()
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(avg_progress))
                            .bg(rgb(0x4fc3f7))
                            .rounded_sm(),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x4fc3f7))
                    .child(format!(
                        "{} task{}",
                        count,
                        if count == 1 { "" } else { "s" }
                    )),
            )
    }
}
