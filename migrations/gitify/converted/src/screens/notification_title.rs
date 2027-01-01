use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::support::{line, span};
use super::theme::Theme;

#[derive(Clone, Default)]
pub struct NotificationTitlePart {
    pub content: SharedString,
    pub kind: SharedString,
}

#[derive(Default, IntoElement)]
pub struct NotificationTitle {
    pub wrap_notification_title: bool,
    pub parts: Vec<NotificationTitlePart>,
}

impl RenderOnce for NotificationTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .when(!self.wrap_notification_title, |this| this.truncate())
            .child(line(self.parts.into_iter().map(|part| {
                span(part.content).when(part.kind == "code", |this| {
                    this.bg(theme.control_bg_color_hover)
                        .font_family("Consolas")
                })
            })))
    }
}
