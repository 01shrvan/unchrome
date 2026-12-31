use gpui::{Context, Div, Hsla, SharedString, Stateful, div, prelude::*, px};

use super::controls::{avatar, counter, icon_button, named, pressable};
use super::popups::hint;
use crate::host::Action;
use crate::main_view::MainView;
use crate::theme::Theme;

pub const HEADER_HEIGHT: f32 = 32.;

impl MainView {
    pub(super) fn account_header(
        &self,
        account: usize,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = Theme::of(cx);
        let details = &self.host.accounts[account];
        let is_open = self.inbox.is_account_open(account);
        let profile = details.url(details.login);
        let issues = details.url("issues");
        let pulls = details.url("pulls");
        let group = SharedString::from(format!("account-{account}"));

        named(group.clone())
            .group(group.clone())
            .relative()
            .flex()
            .items_center()
            .h(px(HEADER_HEIGHT))
            .w_full()
            .px_1()
            .bg(theme.account)
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_account(account, cx)))
            .child(
                header_name(
                    format!("{group}-profile"),
                    details.avatar,
                    details.login,
                    16.,
                    &theme,
                )
                .child(counter(count, false, &theme))
                .tooltip(hint(
                    format!("Open account profile ↗ ({})", details.host),
                    None,
                ))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.stop_propagation();
                    cx.open_url(&profile);
                })),
            )
            .child(
                rail(&group, theme.account)
                    .child(
                        rail_button(format!("{group}-issues"), "issue-opened", &group, &theme)
                            .tooltip(hint("My issues ↗", None))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.stop_propagation();
                                cx.open_url(&issues);
                            })),
                    )
                    .child(
                        rail_button(format!("{group}-pulls"), "git-pull-request", &group, &theme)
                            .tooltip(hint("My pull requests ↗", None))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.stop_propagation();
                                cx.open_url(&pulls);
                            })),
                    )
                    .child(
                        rail_button(format!("{group}-toggle"), chevron(is_open), &group, &theme)
                            .tooltip(hint(toggle_label(is_open, "account"), None))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_account(account, cx);
                            })),
                    ),
            )
    }

    pub(super) fn repository_header(
        &self,
        place: &str,
        account: usize,
        name: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = Theme::of(cx);
        let is_open = self.inbox.is_repository_open(account, name);
        let ids = self
            .inbox
            .ids_in_repository(account, name, &self.filters, &self.settings);
        let first = ids.first().and_then(|id| self.inbox.find(id));
        let picture = first.map_or("", |notification| notification.repository_avatar);
        let has_unread = ids
            .iter()
            .filter_map(|id| self.inbox.find(id))
            .any(|notification| notification.unread);
        let is_leaving = !ids.is_empty() && ids.iter().all(|id| self.inbox.leaving.contains(id));
        let can_mark_done = has_unread && !self.settings.fetch_read;

        let url = self.host.accounts[account].url(name);
        let group = SharedString::from(format!("{place}-{account}-{name}"));
        let toggled = name.to_string();
        let toggled_by_chevron = toggled.clone();
        let (read, done) = (ids.clone(), ids.clone());

        named(group.clone())
            .group(group.clone())
            .relative()
            .flex()
            .items_center()
            .h(px(HEADER_HEIGHT))
            .w_full()
            .px_1()
            .bg(theme.repository)
            .when(!has_unread, |header| header.opacity(0.5))
            .on_click(
                cx.listener(move |this, _, _, cx| this.toggle_repository(account, &toggled, cx)),
            )
            .child(
                header_name(format!("{group}-open"), picture, name, 18., &theme)
                    .child(counter(ids.len(), false, &theme))
                    .tooltip(hint("Open repository ↗", None))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.open_url(&url);
                    })),
            )
            .when(!is_leaving, |header| {
                header.child(
                    rail(&group, theme.repository)
                        .when(has_unread, |rail| {
                            rail.child(
                                rail_button(format!("{group}-read"), "read", &group, &theme)
                                    .tooltip(hint("Mark repository as read", None))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.act(Action::Read, read.clone(), window, cx);
                                    })),
                            )
                        })
                        .when(can_mark_done, |rail| {
                            rail.child(
                                rail_button(format!("{group}-done"), "check", &group, &theme)
                                    .tooltip(hint("Mark repository as done", None))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.act(Action::Done, done.clone(), window, cx);
                                    })),
                            )
                        })
                        .child(
                            rail_button(
                                format!("{group}-toggle"),
                                chevron(is_open),
                                &group,
                                &theme,
                            )
                            .tooltip(hint(toggle_label(is_open, "repository"), None))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_repository(account, &toggled_by_chevron, cx);
                                },
                            )),
                        ),
                )
            })
    }
}

fn header_name(id: String, picture: &str, name: &str, size: f32, theme: &Theme) -> Stateful<Div> {
    let hover = theme.counter;
    pressable(id, theme)
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .h(px(28.))
        .px(px(7.))
        .rounded(px(6.))
        .text_sm()
        .text_color(theme.text)
        .hover(move |style| style.bg(hover))
        .child(avatar(Some(picture), size, theme))
        .child(div().min_w_0().truncate().child(name.to_string()))
}

pub fn rail(group: &SharedString, fill: Hsla) -> Div {
    div()
        .group_hover(group.clone(), move |style| style.bg(fill))
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .pr_1()
        .flex()
        .items_center()
}

pub fn rail_button(id: String, name: &str, group: &SharedString, theme: &Theme) -> Stateful<Div> {
    icon_button(id, name, 16., theme.muted, theme)
        .opacity(0.)
        .group_hover(group.clone(), |style| style.opacity(1.))
        .focus_visible(|style| style.opacity(1.))
}

fn chevron(is_open: bool) -> &'static str {
    if is_open {
        "chevron-down"
    } else {
        "chevron-right"
    }
}

fn toggle_label(is_open: bool, kind: &str) -> String {
    let verb = if is_open { "Hide" } else { "Show" };
    format!("{verb} {kind} notifications")
}
