use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct StackedPrsPill {
    pub id: SharedString,
    pub is_stacked: bool,
    pub stack_position: f32,
    pub stack_depth: f32,
}

impl RenderOnce for StackedPrsPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let metric = if self.stack_position != 0. && self.stack_depth != 0. {
            SharedString::from(format!("{}/{}", self.stack_position, self.stack_depth))
        } else {
            SharedString::from("")
        };
        let description = if !metric.is_empty() {
            SharedString::from(format!(
                "Stacked pull request: {} of {}",
                self.stack_position, self.stack_depth
            ))
        } else {
            SharedString::from("Stacked pull request")
        };
        if !self.is_stacked {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/stack.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: metric,
                contents: Some(div().child(description.clone()).into_any_element()),
                contents_text: description.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
