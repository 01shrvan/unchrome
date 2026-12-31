#![windows_subsystem = "windows"]

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct Screen {
    rows: usize,
}

impl Render for Screen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0d1117))
            .children((1..=self.rows).map(row))
    }
}

fn row(number: usize) -> impl IntoElement {
    div()
        .px_3()
        .py_1()
        .child(
            div()
                .text_sm()
                .text_color(rgb(0xe6edf3))
                .child(format!("Notification title {number}")),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x8b949e))
                .child(format!("owner/repository #{number}")),
        )
}

fn main() {
    let rows = if std::env::args().any(|arg| arg == "list") { 12 } else { 0 };

    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(400.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            is_resizable: false,
            ..Default::default()
        };
        cx.open_window(options, move |_, cx| cx.new(|_| Screen { rows }))
            .detach_and_log_err(cx);
    });
}
