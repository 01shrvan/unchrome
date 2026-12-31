#![windows_subsystem = "windows"]

use gitify_native::assets::Assets;
use gitify_native::host::SampleHost;
use gitify_native::main_view::{MainView, bind_keys};
use gitify_native::sample::Scenario;
use gitify_native::settings::SettingsFile;
use gitify_native::time::now;
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

fn main() {
    let scenario = std::env::args()
        .nth(1)
        .and_then(|name| Scenario::named(&name))
        .unwrap_or(Scenario::Sample);

    application().with_assets(Assets).run(move |cx: &mut App| {
        bind_keys(cx);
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
                title: Some("Gitify | native port".into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            let host = SampleHost::new(scenario, now());
            let file = SettingsFile::new(SettingsFile::default_path());
            cx.new(|cx| MainView::new(host, file, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
