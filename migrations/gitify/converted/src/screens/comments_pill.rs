use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct CommentsPill {
    pub id: SharedString,
    pub comment_count: f32,
}

impl RenderOnce for CommentsPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let description = if self.comment_count == 1. {
            SharedString::from(format!("{} comment", self.comment_count))
        } else {
            SharedString::from(format!("{} comments", self.comment_count))
        };
        if self.comment_count == 0. {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "string".into(),
                icon: "icons/comment.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: SharedString::from(self.comment_count.to_string()),
                contents: Some(div().child(description.clone()).into_any_element()),
                contents_text: description.clone(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
