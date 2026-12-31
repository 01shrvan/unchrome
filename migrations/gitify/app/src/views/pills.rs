use gpui::{
    AnyView, App, Context, Hsla, Pixels, SharedString, Stateful, TextRun, Window, container_query,
    div, prelude::*, px,
};

use super::controls::{icon, named};
use super::popups::hint;
use crate::model::Notification;
use crate::theme::Theme;

const HEIGHT: f32 = 20.;
const GAP: f32 = 4.;
const TEXT_SIZE: f32 = 10.;
const ICON_SIZE: f32 = 12.;
const SIDES: f32 = 16.;

#[derive(Clone)]
struct Pill {
    icon: &'static str,
    color: Hsla,
    value: String,
    label: String,
}

impl Pill {
    fn width(&self, window: &Window) -> f32 {
        if self.value.is_empty() {
            return SIDES + ICON_SIZE;
        }
        SIDES + ICON_SIZE + GAP + f32::from(text_width(&self.value, window))
    }

    fn draw(&self, group: &SharedString, theme: &Theme) -> Stateful<gpui::Div> {
        let hover = theme.pressed;
        named(format!("{group}-pill-{}", self.icon))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(7.))
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .hover(move |style| style.bg(hover))
            .child(icon(self.icon, ICON_SIZE, self.color))
            .when(!self.value.is_empty(), |pill| {
                pill.child(
                    div()
                        .text_size(px(TEXT_SIZE))
                        .text_color(theme.muted)
                        .child(self.value.clone()),
                )
            })
    }
}

pub fn pill_strip(
    notification: &Notification,
    group: &SharedString,
    theme: &Theme,
) -> Option<impl IntoElement + use<>> {
    let pills = pills(notification, theme);
    if pills.is_empty() {
        return None;
    }

    let group = group.clone();
    let theme = theme.clone();
    let strip = container_query(move |size, window, _| {
        let widths: Vec<f32> = pills.iter().map(|pill| pill.width(window)).collect();
        let more = Pill {
            icon: "kebab-horizontal",
            color: theme.muted,
            value: pills.len().to_string(),
            label: String::new(),
        };
        let fitting = visible_count(&widths, f32::from(size.width), more.width(window));
        let hidden = pills[fitting..].to_vec();

        div()
            .flex()
            .gap(px(GAP))
            .children(pills[..fitting].iter().map(|pill| {
                pill.draw(&group, &theme)
                    .tooltip(hint(pill.label.clone(), None))
            }))
            .when(!hidden.is_empty(), |strip| {
                let more = Pill {
                    value: hidden.len().to_string(),
                    ..more
                };
                strip.child(more.draw(&group, &theme).tooltip(hidden_pills(hidden)))
            })
    });
    Some(div().flex_1().min_w_0().h(px(HEIGHT)).child(strip))
}

pub fn visible_count(widths: &[f32], available: f32, more_width: f32) -> usize {
    let gaps = GAP * widths.len().saturating_sub(1) as f32;
    if widths.iter().sum::<f32>() + gaps <= available {
        return widths.len();
    }

    let mut used = 0.;
    for (index, width) in widths.iter().enumerate() {
        used += width + GAP;
        if used + more_width > available {
            return index;
        }
    }
    widths.len()
}

fn text_width(text: &str, window: &Window) -> Pixels {
    let style = window.text_style();
    let run = TextRun {
        len: text.len(),
        font: style.font(),
        color: style.color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_string()),
            px(TEXT_SIZE),
            &[run],
            None,
        )
        .width
}

struct HiddenPills {
    pills: Vec<Pill>,
}

fn hidden_pills(pills: Vec<Pill>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |_, cx| {
        let pills = pills.clone();
        cx.new(|_| HiddenPills { pills }).into()
    }
}

impl Render for HiddenPills {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div().pt(px(4.)).pl(px(8.)).child(
            named("hidden-pills")
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded(px(3.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popup)
                .shadow_md()
                .text_xs()
                .line_height(px(16.))
                .text_color(theme.text)
                .children(self.pills.iter().map(|pill| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon(pill.icon, ICON_SIZE, pill.color))
                        .child(pill.label.clone())
                })),
        )
    }
}

fn pills(notification: &Notification, theme: &Theme) -> Vec<Pill> {
    let metrics = &notification.metrics;
    let mut pills = Vec::new();
    let mut add = |icon, color, count: usize, label: String| {
        if count > 0 {
            pills.push(Pill {
                icon,
                color,
                value: count.to_string(),
                label,
            });
        }
    };

    let issues: Vec<String> = metrics
        .linked_issues
        .iter()
        .map(|number| format!("#{number}"))
        .collect();
    add(
        "issue-relates-to",
        theme.muted,
        issues.len(),
        format!("Linked to {}", issues.join(", ")),
    );
    add(
        "check",
        theme.green,
        metrics.approved_by.len(),
        format!("{} approved these changes", metrics.approved_by.join(", ")),
    );
    add(
        "file-diff",
        theme.red,
        metrics.changes_requested_by.len(),
        format!(
            "{} requested changes",
            metrics.changes_requested_by.join(", ")
        ),
    );
    add(
        "comment",
        theme.muted,
        metrics.comments as usize,
        format!("{} comments", metrics.comments),
    );
    add(
        "smiley",
        theme.muted,
        metrics.reactions as usize,
        format!("{} reactions", metrics.reactions),
    );
    add(
        "tag",
        theme.muted,
        metrics.labels.len(),
        metrics.labels.join(", "),
    );

    if let Some(milestone) = metrics.milestone {
        let after_issues = usize::from(!issues.is_empty());
        pills.insert(
            after_issues,
            Pill {
                icon: "milestone",
                color: theme.green,
                value: String::new(),
                label: format!("{milestone} (open milestone)"),
            },
        );
    }
    pills
}
