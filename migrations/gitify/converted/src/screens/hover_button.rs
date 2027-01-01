use gpui::prelude::*;
use gpui::{App, BoxShadow, FontWeight, SharedString, Window, div, point, px};

use super::support::{Action, hint, icon};
use super::theme::Theme;

#[derive(IntoElement)]
pub struct HoverButton {
    pub id: SharedString,
    pub enabled: bool,
    pub variant: SharedString,
    pub icon: SharedString,
    pub action: Action,
    pub label: SharedString,
}

impl Default for HoverButton {
    fn default() -> Self {
        Self {
            id: SharedString::default(),
            enabled: true,
            variant: "invisible".into(),
            icon: Default::default(),
            action: Default::default(),
            label: Default::default(),
        }
    }
}

impl RenderOnce for HoverButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        if self.enabled {
            div()
                .id(self.id)
                .flex()
                .items_center()
                .justify_center()
                .gap_1()
                .flex_shrink_0()
                .w_7()
                .h_full()
                .px_2()
                .border_1()
                .border_color(theme.button_invisible_border_color_rest)
                .font_weight(FontWeight::MEDIUM)
                .text_center()
                .text_color(theme.button_invisible_icon_color_rest)
                .cursor_pointer()
                .map(|this| match self.variant.as_ref() {
                    "danger" => this
                        .border_color(theme.button_default_border_color_rest)
                        .bg(theme.button_danger_bg_color_rest)
                        .text_size(px(12.))
                        .text_color(theme.button_danger_fg_color_rest)
                        .shadow_none()
                        .hover(|style| {
                            style
                                .border_color(theme.button_danger_border_color_hover)
                                .bg(theme.button_danger_bg_color_hover)
                                .text_color(theme.button_danger_fg_color_hover)
                                .shadow(vec![
                                    BoxShadow {
                                        color: theme.shadow_3,
                                        offset: point(px(0.), px(1.)),
                                        blur_radius: px(1.),
                                        spread_radius: px(0.),
                                        inset: false,
                                    },
                                    BoxShadow {
                                        color: theme.shadow_3,
                                        offset: point(px(0.), px(1.)),
                                        blur_radius: px(3.),
                                        spread_radius: px(0.),
                                        inset: false,
                                    },
                                ])
                        })
                        .active(|style| {
                            style.bg(theme.button_danger_bg_color_active).shadow_none()
                        }),
                    "default" => this
                        .border_color(theme.button_default_border_color_rest)
                        .bg(theme.button_default_bg_color_rest)
                        .text_size(px(12.))
                        .shadow_none()
                        .hover(|style| style.bg(theme.button_default_bg_color_hover))
                        .active(|style| style.bg(theme.button_default_bg_color_active)),
                    "link" => this
                        .px_0()
                        .border_0()
                        .border_color(theme.button_default_border_color_rest)
                        .text_left()
                        .text_color(theme.fg_color_link),
                    "primary" => this
                        .border_color(theme.button_primary_border_color_rest)
                        .bg(theme.button_primary_bg_color_rest)
                        .text_size(px(12.))
                        .text_color(theme.button_primary_fg_color_rest)
                        .shadow(vec![
                            BoxShadow {
                                color: theme.shadow_3,
                                offset: point(px(0.), px(1.)),
                                blur_radius: px(1.),
                                spread_radius: px(0.),
                                inset: false,
                            },
                            BoxShadow {
                                color: theme.shadow_3,
                                offset: point(px(0.), px(1.)),
                                blur_radius: px(3.),
                                spread_radius: px(0.),
                                inset: false,
                            },
                        ])
                        .hover(|style| style.bg(theme.button_primary_bg_color_hover))
                        .active(|style| {
                            style.bg(theme.button_primary_bg_color_active).shadow_none()
                        }),
                    _ => this
                        .text_size(px(12.))
                        .shadow_none()
                        .hover(|style| style.bg(theme.button_invisible_bg_color_hover))
                        .active(|style| style.bg(theme.button_invisible_bg_color_active)),
                })
                .on_click(self.action.on_click_only())
                .when(!self.label.is_empty(), |this| {
                    this.tooltip(hint(self.label.clone()))
                })
                .child(icon(self.icon))
                .into_any_element()
        } else {
            div().hidden().into_any_element()
        }
    }
}
