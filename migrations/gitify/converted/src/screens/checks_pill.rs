use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct ChecksPill {
    pub id: SharedString,
    pub total: f32,
    pub state: SharedString,
    pub passed: f32,
    pub description: SharedString,
}

impl RenderOnce for ChecksPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.total == 0. {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: match self.state.as_ref() {
                    "SUCCESS" => SharedString::from("icons/check.svg"),
                    "FAILURE" => SharedString::from("icons/x.svg"),
                    "PENDING" => SharedString::from("icons/dot-fill.svg"),
                    _ => SharedString::from(""),
                },
                color: match self.state.as_ref() {
                    "SUCCESS" => SharedString::from("text-gitify-icon-open"),
                    "FAILURE" => SharedString::from("text-gitify-icon-closed"),
                    "PENDING" => SharedString::from("text-gitify-icon-attention"),
                    _ => SharedString::from(""),
                },
                metric: SharedString::from(format!("{}/{}", self.passed, self.total)),
                contents: Some(
                    div()
                        .child(format!("Checks: {}", self.description))
                        .into_any_element(),
                ),
                contents_text: SharedString::from(format!("Checks: {}", self.description)),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
