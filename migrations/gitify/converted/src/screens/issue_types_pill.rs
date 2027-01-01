use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct IssueTypesPill {
    pub id: SharedString,
    pub has_issue_type: bool,
    pub color: SharedString,
    pub issue_type_name: Option<AnyElement>,
    pub issue_type_name_text: SharedString,
}

impl RenderOnce for IssueTypesPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if !self.has_issue_type {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/issue-opened.svg".into(),
                color: self.color,
                contents: self.issue_type_name,
                contents_text: self.issue_type_name_text,
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
