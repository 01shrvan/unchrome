use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};

use super::controls::{icon_button, named, section_title};
use super::popups::hint;
use super::scrollbar::Scrollable;
use crate::main_view::MainView;
use crate::theme::Theme;

impl MainView {
    pub(super) fn page(
        &self,
        id: &'static str,
        icon: &'static str,
        title: &'static str,
        sections: Vec<AnyElement>,
        footer: Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = Theme::of(cx);
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .pl(px(24.))
            .pr(px(32.))
            .pt(px(14.))
            .pb(px(8.))
            .child(
                icon_button("go-back", "arrow-left", 16., theme.muted, &theme)
                    .tooltip(hint("Go back", None))
                    .on_click(cx.listener(|this, _, window, cx| this.go_home(window, cx))),
            )
            .child(section_title(icon, title, &theme));

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        named(SharedString::from(id))
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.page_scroll)
                            .on_scroll(cx.listener(|this, _, _, cx| {
                                this.open_help = None;
                                cx.notify();
                            }))
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .px(px(32.))
                            .pb_4()
                            .children(sections),
                    )
                    .children(self.scrollbar(Scrollable::Page(self.page_scroll.clone()), cx)),
            )
            .child(
                footer
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(48.))
                    .px_2()
                    .bg(theme.footer),
            )
    }
}
