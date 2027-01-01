use gpui::prelude::*;
use gpui::{AnyElement, App, Window, div};

#[derive(Default, IntoElement)]
pub struct SubIssueProgressWheel {
    pub svg: Option<AnyElement>,
}

impl RenderOnce for SubIssueProgressWheel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().children(self.svg)
    }
}
