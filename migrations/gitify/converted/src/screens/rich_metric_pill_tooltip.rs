use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, StyleRefinement, Window, div};

use super::metric_pill_content::MetricPillContent;
use super::support::Action;

#[derive(Default, IntoElement)]
pub struct RichMetricPillTooltip {
    pub id: SharedString,
    pub icon: SharedString,
    pub color: SharedString,
    pub icon_element: Option<AnyElement>,
    pub metric: SharedString,
    pub metric_class_name: StyleRefinement,
    pub on_click: Action,
}

impl RenderOnce for RichMetricPillTooltip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .child(
                div()
                    .id("on-click")
                    .text_center()
                    .cursor_pointer()
                    .on_click(self.on_click.on_click())
                    .child(MetricPillContent {
                        icon: self.icon,
                        color: self.color,
                        icon_element: self.icon_element,
                        metric: self.metric,
                        metric_class_name: self.metric_class_name,
                    }),
            )
            .into_any_element()
    }
}
