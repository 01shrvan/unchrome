use gpui::{Div, div, prelude::*, px};

use crate::theme::Theme;

pub fn splash(
    emoji: &'static str,
    heading: &'static str,
    lines: &[&'static str],
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .text_color(theme.text)
        .child(div().text_size(px(56.)).line_height(px(72.)).child(emoji))
        .child(
            div()
                .text_xl()
                .line_height(px(28.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(heading),
        )
        .children(
            lines
                .iter()
                .map(|line| div().text_sm().text_center().child(*line)),
        )
}
