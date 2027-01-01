use gpui::prelude::*;
use gpui::{App, SharedString, Window, div, px};

use super::avatar_with_fallback::AvatarWithFallback;
use super::support::{Action, hint};

#[derive(Default, IntoElement)]
pub struct NotificationHeader {
    pub id: SharedString,
    pub is_group_by_date: bool,
    pub avatar_url: SharedString,
    pub has_broken_avatar_source: bool,
    pub kind: SharedString,
    pub full_name: SharedString,
    pub open_repository: Action,
    pub show_number: bool,
    pub identifier: SharedString,
}

impl RenderOnce for NotificationHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.is_group_by_date {
            div()
                .id(self.id)
                .py_0p5()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("view-repository")
                                .text_center()
                                .cursor_pointer()
                                .on_click(self.open_repository.on_click_only())
                                .tooltip(hint("Open repository ↗"))
                                .child(AvatarWithFallback {
                                    id: "avatar-with-fallback".into(),
                                    src: self.avatar_url,
                                    has_broken_avatar_source: self.has_broken_avatar_source,
                                    size: 14.,
                                    user_type: self.kind,
                                    name: self.full_name,
                                    ..Default::default()
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .opacity(0.5)
                                .when(!self.show_number, |this| this.hidden())
                                .child(self.identifier),
                        ),
                )
                .into_any_element()
        } else {
            div().hidden().into_any_element()
        }
    }
}
