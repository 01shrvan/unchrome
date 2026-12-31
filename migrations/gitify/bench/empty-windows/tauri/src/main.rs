#![windows_subsystem = "windows"]

use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    let screen = if std::env::args().any(|arg| arg == "list") { "list" } else { "empty" };

    tauri::Builder::default()
        .setup(move |app| {
            let data = std::env::current_exe()?.with_file_name(format!("webview-{screen}"));
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App(format!("{screen}.html").into()))
                .title("empty tauri window")
                .inner_size(500.0, 400.0)
                .resizable(false)
                .data_directory(data)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri window failed to open");
}
