use gpui::prelude::*;
use gpui::{App, SharedString, Window, div, px, relative};

#[derive(Default, IntoElement)]
pub struct EmojiText {
    pub text: SharedString,
}

impl RenderOnce for EmojiText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(72.))
            .line_height(relative(1.))
            .child(self.text)
    }
}
