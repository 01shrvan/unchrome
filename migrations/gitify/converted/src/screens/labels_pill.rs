use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct LabelsPill {
    pub id: SharedString,
    pub labels_length: f32,
    pub field_tokens_length: f32,
    pub props_contents_type: SharedString,
    pub count: f32,
    pub label_group: Option<AnyElement>,
}

impl RenderOnce for LabelsPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if !(self.labels_length != 0. || self.field_tokens_length != 0.) {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: self.props_contents_type,
                icon: "icons/tag.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: SharedString::from(self.count.to_string()),
                contents: Some(
                    if self.labels_length != 0. || self.field_tokens_length != 0. {
                        div().children(self.label_group).into_any_element()
                    } else {
                        div().hidden().into_any_element()
                    },
                ),
                contents_text: if self.labels_length != 0. || self.field_tokens_length != 0. {
                    SharedString::default()
                } else {
                    SharedString::from("")
                },
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
