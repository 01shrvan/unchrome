use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::metric_pill::MetricPill;

#[derive(Default, IntoElement)]
pub struct ReactionsPill {
    pub id: SharedString,
    pub reactions_count: f32,
    pub label_group: Option<AnyElement>,
}

impl RenderOnce for ReactionsPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.reactions_count == 0. {
            div().hidden().into_any_element()
        } else {
            MetricPill {
                id: self.id,
                props_contents_type: "object".into(),
                icon: "icons/smiley.svg".into(),
                color: "text-gitify-icon-muted".into(),
                metric: SharedString::from(self.reactions_count.to_string()),
                contents: Some(div().children(self.label_group).into_any_element()),
                contents_text: SharedString::default(),
                ..Default::default()
            }
            .into_any_element()
        }
    }
}
