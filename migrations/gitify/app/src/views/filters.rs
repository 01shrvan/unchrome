use gpui::{
    AnyElement, Context, Entity, Focusable, KeyDownEvent, Window, deferred, div, prelude::*, px,
};

use super::controls::{button, counter, icon, named, pressable, section_title};
use super::popups::hint;
use crate::filters::{Choice, StateGroup, UserGroup};
use crate::main_view::{MainView, SearchBox};
use crate::model::{Reason, SubjectType, UserType};
use crate::search::{Qualifier, suggestions};
use crate::text_input::TextInput;
use crate::theme::Theme;

const NEEDS_DETAILS: &str =
    "This filter requires the Fetch detailed notifications setting to be enabled.";

impl MainView {
    pub(crate) fn filters_page(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let users = UserType::ALL
            .map(UserGroup::Known)
            .into_iter()
            .chain([UserGroup::Other])
            .map(Choice::User);
        let subjects = SubjectType::ALL.into_iter().map(Choice::Subject);
        let states = StateGroup::ALL.into_iter().map(Choice::State);
        let reasons = Reason::ALL.into_iter().map(Choice::Reason);

        let sections = vec![
            self.search_section(window, cx),
            self.choices(
                "User Type",
                "feed-person",
                &[
                    "Filter notifications by user type.",
                    "Other covers notifications with no author.",
                    NEEDS_DETAILS,
                ],
                users.collect(),
                cx,
            ),
            self.choices(
                "Type",
                "bell",
                &["Filter notifications by type."],
                subjects.collect(),
                cx,
            ),
            self.choices(
                "State",
                "issue-opened",
                &["Filter notifications by state.", NEEDS_DETAILS],
                states.collect(),
                cx,
            ),
            self.choices(
                "Reason",
                "note",
                &["Filter notifications by reason."],
                reasons.collect(),
                cx,
            ),
        ];
        let footer = div().justify_end().child(
            button("clear-filters", &theme)
                .child(icon("filter-remove", 16., theme.muted))
                .child("Clear filters")
                .tooltip(hint("Clear all filters", None))
                .on_click(cx.listener(|this, _, _, cx| this.clear_filters(cx))),
        );

        self.page("filters", "filter", "Filters", sections, footer, cx)
    }

    fn choices(
        &self,
        title: &'static str,
        icon_name: &'static str,
        help: &[&'static str],
        choices: Vec<Choice>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = Theme::of(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(section_title(icon_name, title, &theme).child(self.help(title, help, cx)))
            .children(
                choices
                    .into_iter()
                    .map(|choice| self.choice(choice, &theme, cx)),
            )
            .into_any_element()
    }

    fn choice(
        &self,
        choice: Choice,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_checked = self.filters.has(choice);
        let is_disabled = choice.needs_details() && !self.settings.detailed;
        let count = self
            .inbox
            .notifications
            .iter()
            .filter(|notification| choice.matches(notification))
            .count();
        let id = format!("{choice:?}");
        let help = match choice {
            Choice::Reason(reason) => Some(reason.description()),
            _ => None,
        };

        div()
            .flex()
            .items_center()
            .gap_2()
            .min_h(px(20.))
            .text_sm()
            .when(is_disabled, |row| row.opacity(0.6))
            .child(
                pressable(id.clone(), theme)
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(3.))
                    .child(checkbox(is_checked, theme))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .when(is_disabled, |label| label.line_through())
                            .child(choice.title()),
                    )
                    .when(!is_disabled, |row| {
                        row.on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_filter(choice, cx);
                        }))
                    }),
            )
            .children(help.map(|line| self.help(&id, &[line], cx)))
            .child(counter(count, is_checked, theme))
    }

    fn search_section(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::of(cx);
        let help = [
            "Filter notifications by:",
            "author:handle",
            "commenter:handle",
            "org:name",
            "repo:owner/name",
            "title:word",
            "Upper and lower case are treated the same. Author and commenter require the Fetch detailed notifications setting.",
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(section_title("search", "Search", &theme).child(self.help("Search", &help, cx)))
            .child(self.search_box(SearchBox::Include, window, cx))
            .child(self.search_box(SearchBox::Exclude, window, cx))
            .into_any_element()
    }

    fn search_box(
        &self,
        search_box: SearchBox,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = Theme::of(cx);
        let (label, icon_name, color, id) = match search_box {
            SearchBox::Include => ("Include:", "check-circle-fill", theme.green, "include"),
            SearchBox::Exclude => ("Exclude:", "no-entry-fill", theme.red, "exclude"),
        };
        let input = self.search_input(search_box).clone();
        let tokens = self.search_tokens(search_box).clone();
        let is_focused = input.focus_handle(cx).is_focused(window);
        let popup = is_focused
            .then(|| self.search_suggestions(&input, tokens.is_empty(), cx))
            .flatten();
        let focus = input.focus_handle(cx);

        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .w(px(80.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(icon(icon_name, 14., color))
                    .child(label),
            )
            .child(
                named(format!("{id}-box"))
                    .relative()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(30.))
                    .px_2()
                    .py(px(3.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(if is_focused {
                        theme.accent
                    } else {
                        theme.border
                    })
                    .bg(theme.field)
                    .on_click(move |_, window, cx| window.focus(&focus, cx))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                        let ends_token = matches!(
                            event.keystroke.key.as_str(),
                            "enter" | "tab" | "space" | ","
                        );
                        if ends_token
                            && this.add_token(search_box, cx)
                            && event.keystroke.key != "tab"
                        {
                            cx.stop_propagation();
                        }
                    }))
                    .children(tokens.into_iter().map(|token| {
                        let removed = token.clone();
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .pl_2()
                            .rounded_full()
                            .bg(theme.counter)
                            .text_xs()
                            .child(token.clone())
                            .child(
                                pressable(format!("{id}-remove-{token}"), &theme)
                                    .px_1()
                                    .rounded_full()
                                    .text_color(theme.muted)
                                    .child("×")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.remove_token(search_box, &removed, cx);
                                    })),
                            )
                    }))
                    .child(div().flex_1().min_w(px(80.)).child(input))
                    .children(popup),
            )
    }

    fn search_suggestions(
        &self,
        input: &Entity<TextInput>,
        has_no_tokens: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let theme = Theme::of(cx);
        let text = input.read(cx).text().trim().to_string();
        let is_wanted = if text.is_empty() {
            has_no_tokens
        } else {
            !text.contains(':') || text.ends_with(':')
        };
        let found = suggestions(&text, self.settings.detailed);
        let is_known = Qualifier::ALL
            .iter()
            .any(|qualifier| text.to_ascii_lowercase().starts_with(qualifier.prefix()));
        if !is_wanted || (found.is_empty() && is_known) {
            return None;
        }

        let popup = named("search-suggestions")
            .absolute()
            .top(px(34.))
            .left_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .rounded(px(6.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popup)
            .shadow_md()
            .text_xs()
            .occlude()
            .children(found.iter().map(|qualifier| {
                div()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(qualifier.prefix()),
                    )
                    .child(div().opacity(0.9).child(qualifier.description()))
            }))
            .when(found.is_empty(), |popup| {
                popup.child(
                    "Please use one of the supported filters [author, commenter, org, repo, title]",
                )
            });
        Some(deferred(popup))
    }
}

fn checkbox(is_checked: bool, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.))
        .rounded(px(3.))
        .border_1()
        .border_color(if is_checked {
            theme.checked
        } else {
            theme.border_strong
        })
        .when(is_checked, |square| {
            square
                .bg(theme.checked)
                .child(icon("check", 12., theme.on_checked))
        })
}
