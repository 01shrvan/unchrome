use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gpui::{
    Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, point, px, size,
};

use crate::host::SampleHost;
use crate::main_view::{EXIT_TIME, FETCH_TIME, MainView, bind_keys};
use crate::sample::Scenario;
use crate::settings::SettingsFile;

pub const NOW: i64 = 1_800_000_000;

pub fn settings_path() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let build = std::env::current_exe().unwrap();
    build
        .with_file_name("test-settings")
        .join(format!("{}-{number}", std::process::id()))
        .join("settings.json")
}

pub struct Screen<'a> {
    pub view: Entity<MainView>,
    pub cx: &'a mut VisualTestContext,
}

impl<'a> Screen<'a> {
    pub fn open(scenario: Scenario, cx: &'a mut TestAppContext) -> Screen<'a> {
        Screen::open_with(scenario, settings_path(), cx)
    }

    pub fn open_with(scenario: Scenario, path: PathBuf, cx: &'a mut TestAppContext) -> Screen<'a> {
        let mut screen = Screen::open_loading(scenario, path, cx);
        screen.wait(FETCH_TIME);
        screen
    }

    pub fn open_loading(
        scenario: Scenario,
        path: PathBuf,
        cx: &'a mut TestAppContext,
    ) -> Screen<'a> {
        cx.update(bind_keys);
        let (view, cx) = cx.add_window_view(|window, cx| {
            let host = SampleHost::new(scenario, NOW);
            MainView::new(host, SettingsFile::new(path), window, cx)
        });
        cx.simulate_resize(size(px(500.), px(400.)));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        Screen { view, cx }
    }

    pub fn wait(&mut self, milliseconds: u64) {
        self.cx
            .executor()
            .advance_clock(Duration::from_millis(milliseconds + 1));
        self.cx.run_until_parked();
    }

    pub fn shows(&mut self, name: &'static str) -> bool {
        self.cx.debug_bounds(name).is_some()
    }

    pub fn click(&mut self, name: &'static str) {
        self.press(name, MouseButton::Left);
    }

    pub fn press(&mut self, name: &'static str, button: MouseButton) {
        let position = self.bounds(name).center();
        self.press_at(position, button);
    }

    pub fn hover(&mut self, name: &'static str) {
        let position = self.bounds(name).center();
        self.cx
            .simulate_mouse_move(position, None, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub fn drag(&mut self, name: &'static str, distance: f32) {
        let start = self.bounds(name).center();
        let end = point(start.x, start.y + px(distance));
        let left = MouseButton::Left;
        self.cx.simulate_mouse_move(start, None, Modifiers::none());
        self.cx.simulate_mouse_down(start, left, Modifiers::none());
        self.cx.simulate_mouse_move(end, left, Modifiers::none());
        self.cx.simulate_mouse_up(end, left, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub fn click_empty_part(&mut self, name: &'static str) {
        let bounds = self.bounds(name);
        let position = point(bounds.right() - px(110.), bounds.center().y);
        self.press_at(position, MouseButton::Left);
    }

    fn bounds(&mut self, name: &'static str) -> gpui::Bounds<Pixels> {
        self.cx
            .debug_bounds(name)
            .unwrap_or_else(|| panic!("{name} is not on the screen"))
    }

    fn press_at(&mut self, position: Point<Pixels>, button: MouseButton) {
        self.cx
            .simulate_mouse_move(position, None, Modifiers::none());
        self.cx
            .simulate_mouse_down(position, button, Modifiers::none());
        self.cx
            .simulate_mouse_up(position, button, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub fn act(&mut self, name: &'static str) {
        self.click(name);
        self.wait(EXIT_TIME);
    }

    pub fn keys(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub fn press_enter(&mut self) {
        self.keys("enter");
        self.cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        self.cx.run_until_parked();
    }

    pub fn scroll_to_and_click(&mut self, name: &'static str) {
        for _ in 0..40 {
            let bounds = self.cx.debug_bounds(name);
            if bounds.is_some_and(|bounds| bounds.bottom() < px(345.)) {
                break;
            }
            self.keys("down");
        }
        self.click(name);
    }

    pub fn read<R>(&mut self, read: impl FnOnce(&MainView) -> R) -> R {
        self.cx.update(|_, cx| read(self.view.read(cx)))
    }

    pub fn shown(&mut self) -> Vec<String> {
        self.read(|view| {
            view.inbox
                .shown(&view.filters, &view.settings)
                .map(|notification| notification.id.clone())
                .collect()
        })
    }

    pub fn opened(&mut self) -> String {
        self.cx.opened_url().unwrap_or_default()
    }
}
