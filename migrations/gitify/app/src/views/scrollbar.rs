use gpui::{
    Bounds, Context, ListState, MouseButton, MouseDownEvent, Pixels, ScrollHandle, div, point,
    prelude::*, px,
};

use super::controls::named;
use crate::main_view::MainView;
use crate::theme::Theme;

const WIDTH: f32 = 8.;
const SHORTEST_THUMB: f32 = 24.;

#[derive(Clone)]
pub enum Scrollable {
    List(ListState),
    Page(ScrollHandle),
}

pub struct Drag {
    target: Scrollable,
    pointer: Pixels,
    offset: Pixels,
}

impl Scrollable {
    pub fn offset(&self) -> Pixels {
        match self {
            Scrollable::List(list) => -list.scroll_px_offset_for_scrollbar().y,
            Scrollable::Page(page) => -page.offset().y,
        }
    }

    pub fn max_offset(&self) -> Pixels {
        match self {
            Scrollable::List(list) => list.max_offset_for_scrollbar().y,
            Scrollable::Page(page) => page.max_offset().y,
        }
    }

    pub fn viewport(&self) -> Bounds<Pixels> {
        match self {
            Scrollable::List(list) => list.viewport_bounds(),
            Scrollable::Page(page) => page.bounds(),
        }
    }

    pub fn scroll_to(&self, offset: Pixels) {
        let offset = offset.clamp(px(0.), self.max_offset().max(px(0.)));
        match self {
            Scrollable::List(list) => list.set_offset_from_scrollbar(point(px(0.), -offset)),
            Scrollable::Page(page) => page.set_offset(point(px(0.), -offset)),
        }
    }

    pub fn scroll_to_end(&self) {
        match self {
            Scrollable::List(list) => list.scroll_to_end(),
            Scrollable::Page(_) => self.scroll_to(self.max_offset()),
        }
    }

    fn thumb_height(&self) -> Pixels {
        let height = self.viewport().size.height;
        let total = height + self.max_offset();
        (height * (height / total)).max(px(SHORTEST_THUMB))
    }
}

impl Drag {
    pub fn move_to(&self, pointer: Pixels) {
        let track = self.target.viewport().size.height - self.target.thumb_height();
        if track > px(0.) {
            let moved = (pointer - self.pointer) / track;
            self.target
                .scroll_to(self.offset + self.target.max_offset() * moved);
        }
    }

    pub fn finish(&self) {
        if let Scrollable::List(list) = &self.target {
            list.scrollbar_drag_ended();
        }
    }
}

impl MainView {
    pub(super) fn scrollbar(
        &self,
        target: Scrollable,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let theme = Theme::of(cx);
        let furthest = target.max_offset();
        if furthest <= px(1.) {
            return None;
        }

        let thumb = target.thumb_height();
        let track = target.viewport().size.height - thumb;
        let top = track * (target.offset() / furthest).clamp(0., 1.);
        let hover = theme.border_strong;

        Some(
            div()
                .absolute()
                .top_0()
                .right_0()
                .w(px(WIDTH))
                .h_full()
                .child(
                    named("scrollbar")
                        .absolute()
                        .top(top)
                        .w_full()
                        .h(thumb)
                        .rounded_full()
                        .bg(theme.border)
                        .hover(move |style| style.bg(hover))
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                if let Scrollable::List(list) = &target {
                                    list.scrollbar_drag_started();
                                }
                                this.drag = Some(Drag {
                                    target: target.clone(),
                                    pointer: event.position.y,
                                    offset: target.offset(),
                                });
                            }),
                        ),
                ),
        )
    }
}
