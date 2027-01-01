export const SUPPORT = `use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    AnyView, App, ClickEvent, Fill, Hsla, MouseDownEvent, SharedString, StyleRefinement, Styled,
    StyledText, Window, div, px, svg,
};

use super::theme::Theme;

type Run = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Default)]
pub struct Action(Option<Run>);

impl Action {
    pub fn new(run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self(Some(Rc::new(run)))
    }

    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }

    pub fn run(&self, window: &mut Window, cx: &mut App) {
        if let Some(run) = &self.0 {
            run(window, cx);
        }
    }

    pub fn on_click(self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        move |_, window, cx| self.run(window, cx)
    }

    pub fn on_click_only(self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        move |_, window, cx| {
            cx.stop_propagation();
            self.run(window, cx);
        }
    }

    pub fn on_mouse_down(self) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        move |_, window, cx| self.run(window, cx)
    }
}

#[derive(IntoElement)]
pub struct Icon {
    path: SharedString,
    style: StyleRefinement,
}

pub fn icon(path: impl Into<SharedString>) -> Icon {
    Icon {
        path: path.into(),
        style: StyleRefinement::default().size(px(16.)),
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color: Hsla = self.style.text.color.unwrap_or(window.text_style().color);
        let mut shape = svg().flex_none().path(self.path);
        shape.style().refine(&self.style);
        shape.text_color(color)
    }
}

#[derive(IntoElement)]
pub struct Span {
    text: SharedString,
    style: StyleRefinement,
}

pub fn span(text: impl Into<SharedString>) -> Span {
    Span {
        text: text.into(),
        style: StyleRefinement::default(),
    }
}

impl Styled for Span {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Span {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        line([self])
    }
}

#[derive(IntoElement)]
pub struct Line(Vec<Span>);

pub fn line(spans: impl IntoIterator<Item = Span>) -> Line {
    Line(spans.into_iter().collect())
}

impl RenderOnce for Line {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let around = window.text_style();
        let mut text = String::new();
        let mut runs = Vec::new();
        for span in self.0 {
            let mut style = around.clone();
            style.refine(&span.style.text);
            if around.text_overflow.is_some() {
                style.font_family = around.font_family.clone();
            }
            let mut run = style.to_run(span.text.len());
            if let Some(Fill::Color(color)) = span.style.background {
                run.background_color = color.as_solid();
            }
            text.push_str(&span.text);
            runs.push(run);
        }
        StyledText::new(text).with_runs(runs)
    }
}

struct Hint(SharedString);

impl Render for Hint {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .mt_2()
            .ml_2()
            .max_w(px(320.))
            .px_2()
            .py_1()
            .rounded(px(6.))
            .bg(theme.hint_background)
            .text_color(theme.hint_text)
            .text_size(px(12.))
            .child(self.0.clone())
    }
}

pub fn hint(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Hint(text.clone())).into()
}
`;
