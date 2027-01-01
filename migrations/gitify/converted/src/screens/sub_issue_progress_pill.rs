use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::metric_pill::MetricPill;
use super::sub_issue_progress_wheel::SubIssueProgressWheel;

#[derive(Default, IntoElement)]
pub struct SubIssueProgressPill {
    pub id: SharedString,
    pub has_progress: bool,
    pub total: f32,
    pub completed: f32,
    pub svg: Option<AnyElement>,
    pub percent_completed: f32,
}

impl RenderOnce for SubIssueProgressPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let is_completed = self.completed == self.total;
        let description = SharedString::from(format!(
            "Sub-issues: {} of {} completed ({}%)",
            self.completed, self.total, self.percent_completed
        ));
        if !self.has_progress || self.total == 0. {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                color: if is_completed {
                    SharedString::from("text-gitify-icon-done")
                } else {
                    SharedString::from("text-gitify-icon-muted")
                },
                icon_element: Some(SubIssueProgressWheel { svg: self.svg }.into_any_element()),
                metric: SharedString::from(format!("{}/{}", self.completed, self.total)),
                contents: Some(div().child(description.clone()).into_any_element()),
                contents_text: description.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
