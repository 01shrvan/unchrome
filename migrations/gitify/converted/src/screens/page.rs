use gpui::prelude::*;
use gpui::{App, Div, FontWeight, div, px, relative};

use super::theme::Theme;

pub fn page(cx: &App) -> Div {
    let theme = Theme::of(cx);
    div()
        .size_full()
        .bg(theme.bg_color_default)
        .text_size(px(14.))
        .line_height(relative(1.5))
        .font_weight(FontWeight::NORMAL)
        .text_color(theme.fg_color_default)
}
