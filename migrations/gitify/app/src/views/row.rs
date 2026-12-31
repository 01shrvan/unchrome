use std::ops::Range;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, ClickEvent, Context, Div, HighlightStyle, Hsla,
    MouseButton, SharedString, StyledText, div, ease_out_quint, prelude::*, px,
};

use super::controls::{avatar, icon, icon_button, named, pressable};
use super::headers::{rail, rail_button};
use super::pills::pill_strip;
use super::popups::hint;
use crate::host::Action;
use crate::main_view::{EXIT_TIME, MainView};
use crate::model::{Notification, State, SubjectType, UserType};
use crate::settings::GroupBy;
use crate::theme::Theme;
use crate::time::{now, relative};

const TALLEST_ROW: f32 = 60.;

impl MainView {
    pub(super) fn row(&self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(notification) = self.inbox.find(id) else {
            return div().into_any_element();
        };
        let theme = Theme::of(cx);
        let is_leaving = self.inbox.leaving.contains(id);
        let group = SharedString::from(format!("row-{id}"));
        let hover = theme.hover;
        let (icon_name, icon_color) = type_icon(notification, &theme);
        let (copied, copied_by_key) = (id.to_string(), id.to_string());

        let row = named(group.clone())
            .group(group.clone())
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .pl(px(11.))
            .pr_1()
            .pt(px(2.))
            .pb(px(3.))
            .border_b_1()
            .border_color(theme.border_faint)
            .text_color(theme.text)
            .hover(move |style| style.bg(hover))
            .when(!notification.unread, |row| row.opacity(0.5))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.copy_link(&copied, cx)),
            )
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if keystroke.modifiers.control && keystroke.key == "c" {
                    cx.stop_propagation();
                    this.copy_link(&copied_by_key, cx);
                }
            }))
            .child(
                named(format!("{group}-type"))
                    .child(icon(icon_name, 18., icon_color))
                    .tooltip(hint(notification.type_label(), None)),
            )
            .child(self.row_content(notification, &group, &theme, cx))
            .when(!is_leaving, |row| {
                row.child(self.row_actions(notification, &group, &theme, cx))
            })
            .when(self.copied.as_deref() == Some(id), |row| {
                row.child(copied_message(&theme))
            });

        if !is_leaving {
            return row.into_any_element();
        }
        row.overflow_hidden()
            .with_animation(
                SharedString::from(format!("{group}-exit")),
                Animation::new(Duration::from_millis(EXIT_TIME)).with_easing(ease_out_quint()),
                |row, progress| {
                    let left = 1. - progress;
                    row.opacity(left).max_h(px(TALLEST_ROW * left))
                },
            )
            .into_any_element()
    }

    fn row_content(
        &self,
        notification: &Notification,
        group: &SharedString,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = notification.id.clone();
        let by_date = self.settings.group_by == GroupBy::Date;
        let wraps = self.settings.wrap_title;
        let reference = notification
            .reference
            .clone()
            .filter(|_| !by_date && self.settings.show_reference);

        pressable(format!("{group}-open"), theme)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .rounded(px(3.))
            .text_sm()
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.open(&id, window, cx);
            }))
            .when(by_date, |content| {
                content.child(repository_line(notification, theme))
            })
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .w_full()
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .when(!wraps, |title| title.truncate())
                            .child(title(&notification.title, theme.code)),
                    )
                    .children(reference.map(|reference| {
                        div()
                            .flex_none()
                            .mr_2()
                            .text_size(px(10.))
                            .opacity(0.5)
                            .group_hover(group.clone(), |style| style.opacity(0.))
                            .child(reference.trim_start_matches('#').to_string())
                    })),
            )
            .child(self.row_footer(notification, group, theme))
    }

    fn row_footer(
        &self,
        notification: &Notification,
        group: &SharedString,
        theme: &Theme,
    ) -> impl IntoElement + use<> {
        let reason = notification.reason;
        let updated = relative(notification.updated_at, now());
        let words = if reason.is_generic_update() {
            format!("Updated {updated}")
        } else {
            format!("{}  ·  Updated {updated}", reason.title())
        };
        let user = notification.user();
        let person = user.map_or("No author details".to_string(), |user| {
            let kind = match user.kind {
                UserType::User => "",
                UserType::Bot => " (bot)",
                UserType::Organization => " (organization)",
            };
            format!("{}{kind}", user.login)
        });

        div()
            .flex()
            .items_center()
            .gap_2()
            .mt(px(3.))
            .min_h(px(16.))
            .pr(px(88.))
            .text_xs()
            .line_height(px(16.))
            .opacity(0.8)
            .child(
                named(format!("{group}-user"))
                    .child(avatar(user.and_then(|user| user.avatar), 14., theme))
                    .tooltip(hint(person, None)),
            )
            .child(
                named(format!("{group}-reason"))
                    .flex_none()
                    .child(words)
                    .tooltip(hint(reason.description(), None)),
            )
            .when(self.settings.show_metrics, |footer| {
                footer.children(pill_strip(notification, group, theme))
            })
    }

    fn row_actions(
        &self,
        notification: &Notification,
        group: &SharedString,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let can_mark_done = notification.unread && !self.settings.fetch_read;
        let failed = self.inbox.failed.get(&notification.id).copied();
        let actions = [
            (Action::Read, "read", "Mark as read", notification.unread),
            (Action::Done, "check", "Mark as done", can_mark_done),
            (
                Action::Unsubscribe,
                "bell-slash",
                "Unsubscribe from thread",
                true,
            ),
        ];

        rail(group, theme.hover).children(
            actions
                .into_iter()
                .filter(|(.., is_available)| *is_available)
                .map(|(action, icon_name, label, _)| {
                    let id = notification.id.clone();
                    let button_id = format!("{group}-{icon_name}");
                    let has_failed = failed == Some(action);
                    let button = if has_failed {
                        icon_button(button_id, icon_name, 16., theme.danger, theme)
                    } else {
                        rail_button(button_id, icon_name, group, theme)
                    };
                    let label = if has_failed {
                        format!("{label} failed. The server refused this action.")
                    } else {
                        label.to_string()
                    };
                    button.tooltip(hint(label, None)).on_click(cx.listener(
                        move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.act(action, vec![id.clone()], window, cx);
                        },
                    ))
                }),
        )
    }
}

fn repository_line(notification: &Notification, theme: &Theme) -> Div {
    let reference = notification.reference.clone().unwrap_or_default();
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .text_color(theme.muted)
        .child(avatar(Some(notification.repository_avatar), 14., theme))
        .child(notification.repository.clone())
        .child(reference)
}

fn copied_message(theme: &Theme) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            named("link-copied")
                .px_2()
                .py_1()
                .rounded(px(3.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popup)
                .shadow_md()
                .text_xs()
                .child("Link copied"),
        )
}

pub fn split_code(text: &str) -> (String, Vec<Range<usize>>) {
    let mut plain = String::new();
    let mut code = Vec::new();
    let mut rest = text;

    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        let Some(length) = after.find('`').filter(|length| *length > 0) else {
            break;
        };
        plain.push_str(&rest[..start]);
        let from = plain.len();
        plain.push_str(&after[..length]);
        code.push(from..plain.len());
        rest = &after[length + 1..];
    }
    plain.push_str(rest);
    (plain, code)
}

fn title(text: &str, code_background: Hsla) -> StyledText {
    let (plain, code) = split_code(text);
    let style = HighlightStyle {
        background_color: Some(code_background),
        ..HighlightStyle::default()
    };
    StyledText::new(plain).with_highlights(code.into_iter().map(move |range| (range, style)))
}

fn type_icon(notification: &Notification, theme: &Theme) -> (&'static str, Hsla) {
    let color = match notification.state {
        Some(State::Open | State::Reopened) => theme.green,
        Some(State::Closed) => theme.red,
        Some(State::Merged | State::Completed) => theme.purple,
        Some(State::MergeQueue) => theme.yellow,
        Some(State::Draft | State::NotPlanned) | None => theme.muted,
    };
    let name = match (notification.kind, notification.state) {
        (SubjectType::Issue, Some(State::Closed | State::Completed)) => "issue-closed",
        (SubjectType::Issue, Some(State::NotPlanned)) => "skip",
        (SubjectType::Issue, Some(State::Reopened)) => "issue-reopened",
        (SubjectType::Issue, _) => "issue-opened",
        (SubjectType::PullRequest, Some(State::Draft)) => "git-pull-request-draft",
        (SubjectType::PullRequest, Some(State::Closed)) => "git-pull-request-closed",
        (SubjectType::PullRequest, Some(State::MergeQueue)) => "git-merge-queue",
        (SubjectType::PullRequest, Some(State::Merged)) => "git-merge",
        (SubjectType::PullRequest, _) => "git-pull-request",
        (SubjectType::Discussion, _) => "comment-discussion",
        (SubjectType::Commit, _) => "git-commit",
        (SubjectType::Release, _) => "tag",
        (SubjectType::AgentSessionThread, _) => "agent",
        (SubjectType::CheckSuite | SubjectType::WorkflowRun, _) => "rocket",
        (SubjectType::RepositoryDependabotAlertsThread, _) => "dependabot",
    };
    (name, color)
}
