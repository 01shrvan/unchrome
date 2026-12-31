use gpui::{
    Anchor, AnyView, App, Context, SharedString, Window, anchored, deferred, div, prelude::*, px,
};

use super::controls::{icon_button, named};
use crate::main_view::MainView;
use crate::theme::Theme;

struct Hint {
    text: SharedString,
    key: Option<&'static str>,
}

impl Render for Hint {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div().pt(px(4.)).pl(px(8.)).child(
            named("hint")
                .flex()
                .items_center()
                .gap_2()
                .max_w(px(260.))
                .px_2()
                .py(px(3.))
                .rounded(px(6.))
                .bg(theme.tooltip)
                .text_xs()
                .line_height(px(16.))
                .text_color(theme.on_tooltip)
                .child(self.text.clone())
                .children(self.key.map(|key| {
                    div()
                        .flex_none()
                        .px_1()
                        .rounded(px(3.))
                        .bg(theme.counter)
                        .child(key.to_uppercase())
                })),
        )
    }
}

pub fn hint(
    text: impl Into<SharedString>,
    key: Option<&'static str>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| {
        let text = text.clone();
        cx.new(|_| Hint { text, key }).into()
    }
}

impl MainView {
    pub(super) fn help(
        &self,
        name: &str,
        lines: &[&'static str],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = Theme::of(cx);
        let id = SharedString::from(format!("help-{name}"));
        let is_open = self.open_help.as_ref() == Some(&id);
        let toggled = id.clone();

        icon_button(id.clone(), "question", 16., theme.accent, &theme)
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                let was_open = this.open_help.as_ref() == Some(&toggled);
                this.open_help = (!was_open).then(|| toggled.clone());
                cx.notify();
            }))
            .when(is_open, |button| {
                button.child(deferred(
                    anchored()
                        .anchor(Anchor::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(
                            named(format!("{id}-text"))
                                .mt(px(28.))
                                .w(px(240.))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .p_2()
                                .rounded(px(3.))
                                .border_1()
                                .border_color(theme.border)
                                .bg(theme.popup)
                                .shadow_md()
                                .text_xs()
                                .line_height(px(16.))
                                .text_color(theme.text)
                                .occlude()
                                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                    this.open_help = None;
                                    cx.notify();
                                }))
                                .children(lines.iter().map(|line| div().child(*line))),
                        ),
                ))
            })
    }
}
