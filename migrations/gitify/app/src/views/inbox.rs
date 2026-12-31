use gpui::{AnyElement, Context, Window, div, list, prelude::*, px};

use super::headers::HEADER_HEIGHT;
use super::scrollbar::Scrollable;
use super::splash::splash;
use crate::inbox::Item;
use crate::main_view::{MainView, Status};
use crate::settings::GroupBy;
use crate::theme::Theme;

impl MainView {
    pub(crate) fn inbox_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::of(cx);
        match self.status {
            Status::Loading => {
                return splash("⏳", "Loading", &[], &theme)
                    .size_full()
                    .into_any_element();
            }
            Status::Offline => {
                let lines = [
                    "Your device is offline.",
                    "Please check your network connection.",
                ];
                return splash("🛜", "Network Offline", &lines, &theme)
                    .size_full()
                    .into_any_element();
            }
            Status::Ready => {}
        }

        if self.is_everything_read() {
            return splash(self.all_read_emoji, self.all_read_heading(), &[], &theme)
                .size_full()
                .into_any_element();
        }

        self.estimate_heights(window, cx);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(
                list(
                    self.list.clone(),
                    cx.processor(|this, index: usize, _: &mut Window, cx| this.item(index, cx)),
                )
                .size_full(),
            )
            .children(self.sticky_header(cx))
            .children(self.scrollbar(Scrollable::List(self.list.clone()), cx))
            .into_any_element()
    }

    fn all_read_heading(&self) -> &'static str {
        if self.filters.is_active() {
            "No new filtered notifications"
        } else {
            "No new notifications"
        }
    }

    fn item(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.items.get(index) {
            Some(Item::Account { account, count }) => {
                self.account_header(*account, *count, cx).into_any_element()
            }
            Some(Item::Repository { account, name, .. }) => self
                .repository_header("repository", *account, name, cx)
                .into_any_element(),
            Some(Item::Row { id }) => self.row(id, cx),
            Some(Item::AllRead { .. }) => splash(
                self.all_read_emoji,
                self.all_read_heading(),
                &[],
                &Theme::of(cx),
            )
            .py_4()
            .into_any_element(),
            None => div().into_any_element(),
        }
    }

    fn sticky_header(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.settings.sticky_headers || self.settings.group_by == GroupBy::Date {
            return None;
        }

        let top = self.list.logical_scroll_top();
        let above = self.items.get(..=top.item_ix)?;
        let (index, account, name) =
            above
                .iter()
                .enumerate()
                .rev()
                .find_map(|(index, item)| match item {
                    Item::Repository { account, name, .. } => Some((index, *account, name.clone())),
                    _ => None,
                })?;
        if above[index..]
            .iter()
            .any(|item| matches!(item, Item::Account { .. }))
        {
            return None;
        }
        if index == top.item_ix && top.offset_in_item <= px(0.) {
            return None;
        }

        let next = (index + 1..self.items.len())
            .find(|index| !matches!(self.items[*index], Item::Row { .. }));
        let viewport_top = self.list.viewport_bounds().top();
        let pushed = next
            .and_then(|next| self.list.bounds_for_item(next))
            .map_or(px(0.), |bounds| {
                (bounds.top() - viewport_top - px(HEADER_HEIGHT)).min(px(0.))
            });

        Some(
            div()
                .absolute()
                .top(pushed)
                .left_0()
                .w_full()
                .bg(Theme::of(cx).background)
                .occlude()
                .child(self.repository_header("sticky", account, &name, cx)),
        )
    }
}
