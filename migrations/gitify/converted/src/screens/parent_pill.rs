use gpui::prelude::*;
use gpui::{App, SharedString, StyleRefinement, Window, div};

use super::metric_pill::MetricPill;
use super::support::Action;

#[derive(Default, IntoElement)]
pub struct ParentPill {
    pub id: SharedString,
    pub has_parent: bool,
    pub number: f32,
    pub handle_click: Action,
    pub title: SharedString,
}

impl RenderOnce for ParentPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let label = SharedString::from(format!("Parent issue: #{} {}", self.number, self.title));
        if !self.has_parent {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/issue-tracked-by.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: SharedString::from(format!("#{}", self.number)),
                metric_class_name: StyleRefinement::default().max_w_40().truncate(),
                on_click: self.handle_click,
                contents: Some(div().child(label.clone()).into_any_element()),
                contents_text: label.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
