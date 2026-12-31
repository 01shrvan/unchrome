use gpui::Keystroke;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Inbox,
    Filters,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Home,
    Notifications,
    FocusedMode,
    Filters,
    Issues,
    PullRequests,
    Refresh,
    Settings,
    Quit,
}

impl Shortcut {
    const ALL: [Shortcut; 9] = [
        Shortcut::Home,
        Shortcut::Notifications,
        Shortcut::FocusedMode,
        Shortcut::Filters,
        Shortcut::Issues,
        Shortcut::PullRequests,
        Shortcut::Refresh,
        Shortcut::Settings,
        Shortcut::Quit,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Shortcut::Home => "h",
            Shortcut::Notifications => "n",
            Shortcut::FocusedMode => "w",
            Shortcut::Filters => "f",
            Shortcut::Issues => "i",
            Shortcut::PullRequests => "p",
            Shortcut::Refresh => "r",
            Shortcut::Settings => "s",
            Shortcut::Quit => "q",
        }
    }

    pub fn from_keystroke(keystroke: &Keystroke, page: Page) -> Option<Shortcut> {
        let modifiers = keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform {
            return None;
        }

        let key = keystroke.key.to_lowercase();
        Shortcut::ALL
            .into_iter()
            .filter(|shortcut| *shortcut != Shortcut::Quit || page == Page::Settings)
            .find(|shortcut| shortcut.key() == key)
    }
}
