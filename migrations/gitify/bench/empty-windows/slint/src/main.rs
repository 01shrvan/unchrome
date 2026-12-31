#![windows_subsystem = "windows"]

slint::slint! {
    export component Screen inherits Window {
        in property <int> rows;
        title: "empty slint window";
        width: 500px;
        height: 400px;
        background: #0d1117;

        VerticalLayout {
            alignment: start;
            for number in root.rows: VerticalLayout {
                padding-left: 12px;
                padding-right: 12px;
                padding-top: 4px;
                padding-bottom: 4px;
                Text {
                    text: "Notification title " + (number + 1);
                    color: #e6edf3;
                    font-size: 14px;
                }
                Text {
                    text: "owner/repository #" + (number + 1);
                    color: #8b949e;
                    font-size: 12px;
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);
    let renderer = if has("software") { "software" } else { "femtovg" };

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.into())
        .select()?;

    let screen = Screen::new()?;
    screen.set_rows(if has("list") { 12 } else { 0 });
    screen.run()
}
