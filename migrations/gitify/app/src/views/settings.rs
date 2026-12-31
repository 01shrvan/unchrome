use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px};

use super::controls::{button, icon, icon_button, named, pressable, section_title};
use super::popups::hint;
use crate::links::PROJECT;
use crate::main_view::MainView;
use crate::settings::{GroupBy, Settings, ThemeChoice, Toggle};
use crate::shortcuts::Shortcut;
use crate::theme::Theme;

impl MainView {
    pub(crate) fn settings_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let sections = vec![
            self.appearance_section(&theme, cx),
            self.inbox_section(&theme, cx),
        ];
        let footer = div()
            .justify_between()
            .child(
                button("settings-version", &theme)
                    .child(concat!(
                        "Unofficial Gitify port ",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .tooltip(hint("Open the project page ↗", None))
                    .on_click(|_, _, cx| cx.open_url(PROJECT)),
            )
            .child(
                button("settings-quit", &theme)
                    .child(icon("x-circle", 16., theme.danger))
                    .tooltip(hint("Quit", Some(Shortcut::Quit.key())))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.run(Shortcut::Quit, window, cx);
                    })),
            );

        self.page("settings", "gear", "Settings", sections, footer, cx)
    }

    fn appearance_section(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let options = [
            ("System", ThemeChoice::System),
            ("Light", ThemeChoice::Light),
            ("Dark", ThemeChoice::Dark),
        ];
        let choices = segments(theme).children(options.map(|(label, value)| {
            segment(label, self.settings.theme == value, theme).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.change_settings(cx, |settings| settings.theme = value);
                    this.apply_theme(window, cx);
                },
            ))
        }));

        section("paintbrush", "Appearance", theme)
            .child(self.setting(
                "Theme",
                &["System follows the light or dark setting of your computer."],
                choices,
                theme,
                cx,
            ))
            .into_any_element()
    }

    fn inbox_section(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let by_repository = self.settings.group_by == GroupBy::Repository;
        let has_one_account = self.host.accounts.len() == 1;

        section("inbox", "Inbox", theme)
            .child(group("download", "Fetch", theme))
            .child(self.setting(
                "Fetch interval",
                &["Check for new notifications at this interval."],
                self.interval(theme, cx),
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::FetchAll,
                "Fetch all notifications",
                &[
                    "When checked, fetch all notifications from your inbox.",
                    "When unchecked, fetch only the first page of notifications.",
                ],
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::FetchRead,
                "Fetch read and done notifications",
                &[
                    "Fetch all notifications including read and done.",
                    "GitHub's API does not distinguish between read and done, so Mark as done is unavailable while this is on.",
                ],
                theme,
                cx,
            ))
            .child(group("list-unordered", "List", theme))
            .child(self.setting(
                "Group by",
                &[
                    "Repository groups notifications by repository name.",
                    "Date shows notifications in chronological order.",
                ],
                self.group_by(theme, cx),
                theme,
                cx,
            ))
            .when(by_repository, |section| {
                section.child(self.toggle_row(
                    Toggle::StickyHeaders,
                    "Sticky repository headers",
                    &["Keep the current repository header at the top of the inbox as you scroll."],
                    theme,
                    cx,
                ))
            })
            .when(has_one_account, |section| {
                section.child(self.toggle_row(
                    Toggle::AccountHeader,
                    "Show account header",
                    &["Show your avatar, username, and quick links above the notifications list."],
                    theme,
                    cx,
                ))
            })
            .child(self.toggle_row(
                Toggle::WrapTitle,
                "Show full notification title",
                &["Wrap long notification titles onto multiple lines instead of truncating them."],
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::ShowReference,
                "Show reference",
                &["Show the reference where available, such as #123, a1b2c3d or v1.2.3."],
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::DelayRemoval,
                "Delay notification removal",
                &["Keep the notification in the list after interacting with it until the next refresh."],
                theme,
                cx,
            ))
            .child(group("mark-github", "GitHub", theme))
            .child(self.toggle_row(
                Toggle::Participating,
                "Fetch only participating",
                &[
                    "When checked, fetch only participating notifications.",
                    "When unchecked, fetch participating and watching notifications.",
                ],
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::Detailed,
                "Fetch detailed notifications",
                &["Add user and state information to notifications. Metrics need this."],
                theme,
                cx,
            ))
            .when(self.settings.detailed, |section| {
                section.child(self.toggle_row(
                    Toggle::ShowMetrics,
                    "Show notification metrics",
                    &["Show linked issues, reactions, reviews, comments, labels and milestones."],
                    theme,
                    cx,
                ))
            })
            .child(self.toggle_row(
                Toggle::DoneOnOpen,
                "Mark as done on open",
                &["Mark a notification as done, not just read, when you open it."],
                theme,
                cx,
            ))
            .child(self.toggle_row(
                Toggle::DoneOnUnsubscribe,
                "Mark as done on unsubscribe",
                &["Mark a notification as done, not just read, when you unsubscribe."],
                theme,
                cx,
            ))
            .into_any_element()
    }

    fn setting(
        &self,
        label: &'static str,
        help: &[&'static str],
        control: impl IntoElement,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .py(px(8.))
            .border_b_1()
            .border_color(theme.border_faint)
            .text_sm()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .min_w_0()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(label)
                    .child(self.help(label, help, cx)),
            )
            .child(div().flex_none().child(control))
    }

    fn toggle_row(
        &self,
        toggle: Toggle,
        label: &'static str,
        help: &[&'static str],
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_on = self.settings.is_on(toggle);
        let control = pressable(format!("{toggle:?}"), theme)
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(6.))
            .child(div().text_xs().child(if is_on { "On" } else { "Off" }))
            .child(switch(is_on, theme))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_setting(toggle, cx)));
        self.setting(label, help, control, theme, cx)
    }

    fn interval(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let minutes = self.settings.fetch_minutes;
        let unit = if minutes == 1 { "minute" } else { "minutes" };
        let step = |id: &'static str, icon_name: &str, color, label: &'static str| {
            icon_button(id, icon_name, 16., color, theme)
                .rounded(px(0.))
                .tooltip(hint(label, None))
        };

        div()
            .flex()
            .items_center()
            .rounded(px(6.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.control)
            .child(
                step(
                    "interval-less",
                    "dash",
                    theme.muted,
                    "Decrease fetch interval",
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.change_interval(cx, |settings| settings.change_fetch_minutes(-1));
                })),
            )
            .child(
                named("interval")
                    .px_2()
                    .text_xs()
                    .child(format!("{minutes} {unit}")),
            )
            .child(
                step(
                    "interval-more",
                    "plus",
                    theme.muted,
                    "Increase fetch interval",
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.change_interval(cx, |settings| settings.change_fetch_minutes(1));
                })),
            )
            .child(
                step(
                    "interval-reset",
                    "sync",
                    theme.danger,
                    "Reset fetch interval",
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.change_interval(cx, |settings| {
                        settings.fetch_minutes = Settings::default().fetch_minutes;
                    });
                })),
            )
    }

    fn group_by(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let options = [("Repository", GroupBy::Repository), ("Date", GroupBy::Date)];
        segments(theme).children(options.map(|(label, value)| {
            segment(label, self.settings.group_by == value, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.change_settings(cx, |settings| settings.group_by = value);
                },
            ))
        }))
    }
}

fn section(icon_name: &str, title: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .child(section_title(icon_name, title, theme))
}

fn group(icon_name: &str, title: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .pt(px(16.))
        .pb_1()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(icon(icon_name, 14., theme.muted))
        .child(title)
}

fn segments(theme: &Theme) -> Div {
    div()
        .flex()
        .h(px(32.))
        .rounded(px(6.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.track)
}

fn segment(label: &'static str, is_selected: bool, theme: &Theme) -> Stateful<Div> {
    pressable(SharedString::from(format!("choice-{label}")), theme)
        .flex()
        .items_center()
        .px_3()
        .rounded(px(5.))
        .when(is_selected, |segment| {
            segment
                .bg(theme.knob)
                .border_color(theme.border_strong)
                .font_weight(gpui::FontWeight::SEMIBOLD)
        })
        .child(label)
}

fn switch(is_on: bool, theme: &Theme) -> impl IntoElement + use<> {
    let knob = div()
        .w(px(23.))
        .h_full()
        .rounded(px(5.))
        .border_1()
        .border_color(theme.border_strong)
        .bg(theme.knob);
    let mark = div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .child(if is_on {
            div().w(px(1.5)).h(px(9.)).bg(theme.on_checked)
        } else {
            div()
                .size(px(9.))
                .rounded_full()
                .border_1()
                .border_color(theme.muted)
        });
    let track = div()
        .flex()
        .w(px(48.))
        .h(px(24.))
        .rounded(px(6.))
        .border_1();

    if is_on {
        track
            .border_color(theme.checked)
            .bg(theme.checked)
            .child(mark)
            .child(knob)
    } else {
        track
            .border_color(theme.border)
            .bg(theme.track)
            .child(knob)
            .child(mark)
    }
}
