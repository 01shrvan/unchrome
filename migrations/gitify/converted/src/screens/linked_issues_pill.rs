use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::metric_pill::MetricPill;
use super::support::Action;

#[derive(Default, IntoElement)]
pub struct LinkedIssuesPill {
    pub id: SharedString,
    pub linked_issues_length: f32,
    pub open_external_link: Action,
    pub issues: SharedString,
}

impl RenderOnce for LinkedIssuesPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let description = if self.linked_issues_length == 1. {
            SharedString::from(format!("Linked issue: {}", self.issues))
        } else {
            SharedString::from(format!("Linked issues: {}", self.issues))
        };
        if self.linked_issues_length == 0. {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/issue-relates-to.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: SharedString::from(self.linked_issues_length.to_string()),
                on_click: if self.linked_issues_length == 1. {
                    self.open_external_link
                } else {
                    Action::default()
                },
                contents: Some(div().child(description.clone()).into_any_element()),
                contents_text: description.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
