use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct MilestonePill {
    pub id: SharedString,
    pub has_milestone: bool,
    pub state: SharedString,
    pub title: SharedString,
}

impl RenderOnce for MilestonePill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let is_open = self.state == "OPEN";
        let description = if is_open {
            SharedString::from(format!("Milestone: {} (open)", self.title))
        } else {
            SharedString::from(format!("Milestone: {} (closed)", self.title))
        };
        if !self.has_milestone {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/milestone.svg".into(),
                color: if is_open {
                    SharedString::from("text-gitify-icon-open")
                } else {
                    SharedString::from("text-gitify-icon-done")
                },
                contents: Some(div().child(description.clone()).into_any_element()),
                contents_text: description.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
