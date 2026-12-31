use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, SharedString, Stateful, Transformation, div, percentage,
    prelude::*, px,
};

use super::controls::{icon, pressable};
use super::popups::hint;
use crate::main_view::MainView;
use crate::shortcuts::{Page, Shortcut};
use crate::theme::Theme;

struct Entry {
    id: &'static str,
    icon: &'static str,
    label: SharedString,
    shortcut: Shortcut,
    is_primary: bool,
}

impl MainView {
    pub(crate) fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let unread = self.inbox.unread_count(&self.filters, &self.settings);
        let shown = self.inbox.shown(&self.filters, &self.settings).count();
        let count_label = if self.settings.fetch_read {
            format!("{shown} notifications ↗")
        } else {
            format!("{unread} unread notifications ↗")
        };
        let focused = self.settings.participating;

        let top = [
            Entry {
                id: "sidebar-home",
                icon: "logo",
                label: "Home".into(),
                shortcut: Shortcut::Home,
                is_primary: false,
            },
            Entry {
                id: "sidebar-notifications",
                icon: "bell",
                label: count_label.into(),
                shortcut: Shortcut::Notifications,
                is_primary: unread > 0,
            },
            Entry {
                id: "sidebar-focused-mode",
                icon: if focused { "crosshairs" } else { "eye" },
                label: if focused {
                    "Focused (participating only)".into()
                } else {
                    "Participating and watching".into()
                },
                shortcut: Shortcut::FocusedMode,
                is_primary: focused,
            },
            Entry {
                id: "sidebar-filters",
                icon: "filter",
                label: "Filter notifications".into(),
                shortcut: Shortcut::Filters,
                is_primary: self.filters.is_active(),
            },
            Entry {
                id: "sidebar-issues",
                icon: "issue-opened",
                label: "My issues ↗".into(),
                shortcut: Shortcut::Issues,
                is_primary: false,
            },
            Entry {
                id: "sidebar-pull-requests",
                icon: "git-pull-request",
                label: "My pull requests ↗".into(),
                shortcut: Shortcut::PullRequests,
                is_primary: false,
            },
        ];
        let bottom = [
            Entry {
                id: "sidebar-refresh",
                icon: "sync",
                label: "Refresh notifications".into(),
                shortcut: Shortcut::Refresh,
                is_primary: false,
            },
            Entry {
                id: "sidebar-settings",
                icon: "gear",
                label: "Settings".into(),
                shortcut: Shortcut::Settings,
                is_primary: false,
            },
        ];

        let column = || div().flex().flex_col().items_center().gap(px(8.));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .justify_between()
            .w(px(40.))
            .h_full()
            .pt(px(16.))
            .pb(px(16.))
            .bg(theme.sidebar)
            .child(column().children(top.map(|entry| self.sidebar_button(entry, &theme, cx))))
            .child(column().children(bottom.map(|entry| self.sidebar_button(entry, &theme, cx))))
    }

    fn sidebar_button(&self, entry: Entry, theme: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_home = entry.shortcut == Shortcut::Home;
        let is_current = matches!(
            (entry.shortcut, self.page),
            (Shortcut::Filters, Page::Filters) | (Shortcut::Settings, Page::Settings)
        );
        let is_spinning = entry.shortcut == Shortcut::Refresh && self.is_fetching;
        let picture = icon(
            entry.icon,
            if is_home { 20. } else { 16. },
            theme.sidebar_icon,
        );
        let shortcut = entry.shortcut;
        let hover = theme.sidebar_hover;

        pressable(entry.id, theme)
            .flex()
            .items_center()
            .justify_center()
            .size(px(28.))
            .rounded(px(6.))
            .when(entry.is_primary, |button| button.bg(theme.active))
            .when(is_current && !entry.is_primary, |button| {
                button.bg(theme.sidebar_hover)
            })
            .when(!entry.is_primary, |button| {
                button.hover(move |style| style.bg(hover))
            })
            .map(|button| {
                if is_spinning {
                    button.child(picture.with_animation(
                        "refresh-spin",
                        Animation::new(Duration::from_secs(1)).repeat(),
                        |picture, progress| {
                            picture
                                .with_transformation(Transformation::rotate(percentage(progress)))
                        },
                    ))
                } else {
                    button.child(picture)
                }
            })
            .tooltip(hint(entry.label, Some(shortcut.key())))
            .on_click(cx.listener(move |this, _, window, cx| this.run(shortcut, window, cx)))
    }
}
