use gpui::prelude::*;
use gpui::{App, BoxShadow, SharedString, Window, div, img, point, px, relative};

use super::support::{hint, icon};
use super::theme::Theme;

#[derive(IntoElement)]
pub struct AvatarWithFallback {
    pub id: SharedString,
    pub src: SharedString,
    pub has_broken_avatar_source: bool,
    pub size: f32,
    pub icon: SharedString,
    pub user_type: SharedString,
    pub name: SharedString,
}

impl Default for AvatarWithFallback {
    fn default() -> Self {
        Self {
            id: SharedString::default(),
            src: Default::default(),
            has_broken_avatar_source: Default::default(),
            size: 16.,
            icon: Default::default(),
            user_type: "User".into(),
            name: Default::default(),
        }
    }
}

impl RenderOnce for AvatarWithFallback {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .when_else(
                self.src.is_empty() || self.has_broken_avatar_source,
                |this| {
                    this.child(
                        icon(if !self.icon.is_empty() {
                            self.icon.clone()
                        } else {
                            match self.user_type.as_ref() {
                                "Bot" => SharedString::from("icons/mark-github.svg"),
                                "Mannequin" => SharedString::from("icons/mark-github.svg"),
                                "Organization" => SharedString::from("icons/organization.svg"),
                                _ => SharedString::from("icons/feed-person.svg"),
                            }
                        })
                        .size(px(self.size)),
                    )
                },
                |this| {
                    this.child(
                        img(self.src.clone())
                            .max_w_full()
                            .rounded_full()
                            .line_height(relative(1.))
                            .overflow_hidden()
                            .shadow(vec![BoxShadow {
                                color: theme.shadow,
                                offset: point(px(0.), px(0.)),
                                blur_radius: px(0.),
                                spread_radius: px(1.),
                                inset: false,
                            }]),
                    )
                },
            )
            .when(!self.name.is_empty(), |this| {
                this.child(
                    div()
                        .id("avatar-with-fallback")
                        .max_w(px(280.))
                        .truncate()
                        .tooltip(hint(self.name.clone()))
                        .child(self.name.clone()),
                )
            })
    }
}
