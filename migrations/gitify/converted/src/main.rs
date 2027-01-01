mod assets;
mod sample;
mod screens;

use gpui::prelude::*;
use gpui::{App, Bounds, Context, SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size};
use gpui_platform::application;

use screens::page::page;

pub struct Preview {
    pub last_action: SharedString,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = cx.entity();
        page(cx)
            .size_full()
            .relative()
            .child(div().flex().flex_col().children(sample::rows(&preview)))
            .child(div().absolute().bottom_2().left_2().child(self.last_action.clone()))
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(500.), px(400.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Gitify | written by the converter".into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        cx.open_window(options, |_, cx| {
            cx.new(|_| Preview {
                last_action: SharedString::default(),
            })
        })
        .detach_and_log_err(cx);
    });
}
