use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, StyleRefinement, Window, div};

use super::metric_pill_content::MetricPillContent;
use super::rich_metric_pill_tooltip::RichMetricPillTooltip;
use super::support::{Action, hint};

#[derive(Default, IntoElement)]
pub struct MetricPill {
    pub id: SharedString,
    pub props_contents_type: SharedString,
    pub icon: SharedString,
    pub color: SharedString,
    pub icon_element: Option<AnyElement>,
    pub metric: SharedString,
    pub metric_class_name: StyleRefinement,
    pub on_click: Action,
    pub contents: Option<AnyElement>,
    pub contents_text: SharedString,
}

impl RenderOnce for MetricPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.props_contents_type == "string" {
            div()
                .id(self.id)
                .text_center()
                .cursor_pointer()
                .on_click(self.on_click.clone().on_click())
                .when(self.contents.is_some(), |this| {
                    this.tooltip(hint(self.contents_text))
                })
                .child(MetricPillContent {
                    icon: self.icon.clone(),
                    color: self.color.clone(),
                    icon_element: self.icon_element,
                    metric: self.metric.clone(),
                    metric_class_name: self.metric_class_name.clone(),
                })
                .into_any_element()
        } else {
            RichMetricPillTooltip {
                id: self.id,
                icon: self.icon.clone(),
                color: self.color.clone(),
                icon_element: self.icon_element,
                metric: self.metric.clone(),
                metric_class_name: self.metric_class_name.clone(),
                on_click: self.on_click.clone(),
            }
            .into_any_element()
        }
    }
}
