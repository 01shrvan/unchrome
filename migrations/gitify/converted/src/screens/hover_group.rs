use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::theme::Theme;

#[derive(Default, IntoElement)]
pub struct HoverGroup {
    pub bg_color: SharedString,
    pub full_height: bool,
    pub children: Vec<AnyElement>,
}

impl ParentElement for HoverGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HoverGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .pr_1()
            .opacity(0.)
            .map(|this| match self.bg_color.as_ref() {
                "group-hover:bg-gitify-account-rest" => this.group_hover("group", |style| {
                    style.bg(theme.control_bg_color_active).opacity(1.)
                }),
                "group-hover:bg-gitify-account-error" => this.group_hover("group", |style| {
                    style.bg(theme.gitify_account_error_bg).opacity(1.)
                }),
                "group-hover:bg-gitify-repository" => this.group_hover("group", |style| {
                    style.bg(theme.control_bg_color_disabled).opacity(1.)
                }),
                "group-hover:bg-gitify-notification-hover" => this.group_hover("group", |style| {
                    style.bg(theme.control_bg_color_hover).opacity(1.)
                }),
                _ => this.group_hover("group", |style| style.opacity(1.)),
            })
            .when(self.full_height, |this| this.items_stretch())
            .children(self.children)
    }
}
