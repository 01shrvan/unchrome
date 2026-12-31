use gpui::{Div, ElementId, Hsla, SharedString, Stateful, Svg, div, img, prelude::*, px, svg};

use crate::theme::Theme;

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

pub fn avatar(name: Option<&str>, size: f32, theme: &Theme) -> Div {
    let picture = div().flex_none().size(px(size));
    match name {
        Some(name) => picture.child(
            img(SharedString::from(format!("avatars/{name}.png")))
                .size(px(size))
                .rounded_full(),
        ),
        None => picture.child(icon("feed-person", size, theme.text)),
    }
}

pub fn named(id: impl Into<SharedString>) -> Stateful<Div> {
    let id = id.into();
    let selector = id.to_string();
    div()
        .id(ElementId::Name(id))
        .debug_selector(move || selector)
}

pub fn pressable(id: impl Into<SharedString>, theme: &Theme) -> Stateful<Div> {
    let ring = theme.accent;
    named(id)
        .tab_index(0)
        .cursor_pointer()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(move |style| style.border_color(ring))
}

pub fn icon_button(
    id: impl Into<SharedString>,
    name: &str,
    size: f32,
    color: Hsla,
    theme: &Theme,
) -> Stateful<Div> {
    let hover = theme.counter;
    pressable(id, theme)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(6.))
        .hover(move |style| style.bg(hover))
        .child(icon(name, size, color))
}

pub fn button(id: impl Into<SharedString>, theme: &Theme) -> Stateful<Div> {
    let hover = theme.hover;
    pressable(id, theme)
        .flex()
        .items_center()
        .gap_2()
        .h(px(32.))
        .px_3()
        .rounded(px(6.))
        .border_color(theme.border)
        .bg(theme.control)
        .text_sm()
        .text_color(theme.text)
        .hover(move |style| style.bg(hover))
}

pub fn counter(value: usize, checked: bool, theme: &Theme) -> Div {
    div()
        .flex_none()
        .px(px(7.))
        .rounded_full()
        .bg(if checked {
            theme.counter_checked
        } else {
            theme.counter
        })
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text)
        .child(value.to_string())
}

pub fn section_title(name: &str, title: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_base()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text)
        .child(icon(name, 16., theme.text))
        .child(title)
}
