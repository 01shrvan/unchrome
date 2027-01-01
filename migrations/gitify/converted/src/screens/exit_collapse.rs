use gpui::prelude::*;
use gpui::{AnyElement, App, Window, div};

#[derive(Default, IntoElement)]
pub struct ExitCollapse {
    pub is_exiting: bool,
    pub children: Vec<AnyElement>,
}

impl ParentElement for ExitCollapse {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ExitCollapse {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .when(self.is_exiting, |this| this.overflow_hidden().opacity(0.))
            .child(
                div().grid().grid_cols(1).grid_rows(1).child(
                    div()
                        .min_w_0()
                        .min_h_0()
                        .when(self.is_exiting, |this| this.overflow_hidden())
                        .children(self.children),
                ),
            )
    }
}
