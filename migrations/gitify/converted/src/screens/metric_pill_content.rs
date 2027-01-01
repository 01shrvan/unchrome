use gpui::prelude::*;
use gpui::{AnyElement, App, FontWeight, SharedString, StyleRefinement, Window, div, px, relative};

use super::support::icon;
use super::theme::Theme;

#[derive(Default, IntoElement)]
pub struct MetricPillContent {
    pub icon: SharedString,
    pub color: SharedString,
    pub icon_element: Option<AnyElement>,
    pub metric: SharedString,
    pub metric_class_name: StyleRefinement,
}

impl RenderOnce for MetricPillContent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .flex()
            .items_center()
            .h_5()
            .px_1p5()
            .border_1()
            .border_color(theme.border_color_muted)
            .rounded_full()
            .text_size(px(12.))
            .line_height(relative(1.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.fg_color_muted)
            .whitespace_nowrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .when_else(
                        !self.icon.is_empty(),
                        |this| {
                            this.child(
                                icon(self.icon.clone())
                                    .map(|this| match self.color.as_ref() {
                                        "text-gitify-icon-muted" => {
                                            this.text_color(theme.fg_color_muted)
                                        }
                                        "text-gitify-icon-open" => {
                                            this.text_color(theme.gitify_icon_open)
                                        }
                                        "text-gitify-icon-done" => {
                                            this.text_color(theme.gitify_icon_done)
                                        }
                                        "text-gitify-icon-closed" => {
                                            this.text_color(theme.gitify_icon_closed)
                                        }
                                        "text-gitify-icon-attention" => {
                                            this.text_color(theme.gitify_icon_attention)
                                        }
                                        _ => this,
                                    })
                                    .size(px(12.)),
                            )
                        },
                        |this| this.children(self.icon_element),
                    )
                    .when(!self.metric.is_empty(), |this| {
                        this.child(
                            div()
                                .pl_1()
                                .text_size(px(10.))
                                .map(|mut this| {
                                    this.style().refine(&self.metric_class_name);
                                    this
                                })
                                .child(self.metric.clone()),
                        )
                    }),
            )
    }
}
