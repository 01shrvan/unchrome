use gpui::prelude::*;
use gpui::{AnyElement, App, Window, div};

#[derive(Default, IntoElement)]
pub struct Centered {
    pub full_height: bool,
    pub children: Vec<AnyElement>,
}

impl ParentElement for Centered {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Centered {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .p_6()
            .when(self.full_height, |this| {
                this.h(window.viewport_size().height)
            })
            .children(self.children)
    }
}
