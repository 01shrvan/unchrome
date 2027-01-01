use gpui::prelude::*;
use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, px, relative};

use super::centered::Centered;
use super::emoji_text::EmojiText;

#[derive(Default, IntoElement)]
pub struct EmojiSplash {
    pub full_height: bool,
    pub emoji: SharedString,
    pub heading: SharedString,
    pub sub_headings: Vec<SharedString>,
    pub actions: Option<AnyElement>,
}

impl RenderOnce for EmojiSplash {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Centered {
            full_height: self.full_height,
            ..Default::default()
        }
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_6()
                        .child(EmojiText { text: self.emoji })
                        .child(
                            div()
                                .text_size(px(20.))
                                .line_height(relative(1.4))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.heading),
                        ),
                )
                .children(
                    self.sub_headings
                        .into_iter()
                        .map(|description| div().text_center().child(description)),
                )
                .when(self.actions.is_some(), |this| {
                    this.child(div().mt_2().children(self.actions))
                }),
        )
    }
}
