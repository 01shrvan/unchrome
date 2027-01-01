use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::metric_pill_content::MetricPillContent;
use super::support::Action;

#[derive(Default, IntoElement)]
pub struct MetricPills {
    pub id: SharedString,
    pub metric: f32,
    pub pills: Vec<AnyElement>,
    pub count: f32,
    pub hidden_pills_length: f32,
    pub set_is_overflow_open: Action,
}

impl RenderOnce for MetricPills {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .grid()
                    .invisible()
                    .children((0..self.pills.len()).map(|_| {
                        div()
                            .flex_shrink_0()
                            .col_start(1)
                            .row_start(1)
                            .text_center()
                            .cursor_pointer()
                            .child(MetricPillContent {
                                icon: "icons/kebab-horizontal.svg".into(),
                                color: "text-gitify-icon-muted".into(),
                                metric: SharedString::from(self.metric.to_string()),
                                ..Default::default()
                            })
                    })),
            )
            .children(self.pills.into_iter().enumerate().map(|(index, pill)| {
                div()
                    .flex()
                    .flex_shrink_0()
                    .when(index as f32 >= self.count, |this| {
                        this.absolute().top_0().left_0().invisible()
                    })
                    .child(pill)
            }))
            .when(self.hidden_pills_length > 0., |this| {
                this.child(
                    div().flex().flex_shrink_0().child(
                        div()
                            .id("metric-overflow")
                            .flex_shrink_0()
                            .text_center()
                            .cursor_pointer()
                            .on_click(self.set_is_overflow_open.on_click_only())
                            .child(MetricPillContent {
                                icon: "icons/kebab-horizontal.svg".into(),
                                color: "text-gitify-icon-muted".into(),
                                metric: SharedString::from(self.hidden_pills_length.to_string()),
                                ..Default::default()
                            }),
                    ),
                )
            })
    }
}
