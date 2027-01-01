use gpui::prelude::*;
use gpui::{
    AnyElement, App, BoxShadow, MouseButton, SharedString, Window, div, point, px, relative,
};

use super::exit_collapse::ExitCollapse;
use super::hover_button::HoverButton;
use super::hover_group::HoverGroup;
use super::notification_footer::NotificationFooter;
use super::notification_header::NotificationHeader;
use super::notification_title::{NotificationTitle, NotificationTitlePart};
use super::support::{Action, hint, icon};
use super::theme::Theme;

#[derive(Default, IntoElement)]
pub struct NotificationRow {
    pub id: SharedString,
    pub is_animating_exit: bool,
    pub unread: bool,
    pub icon_color: SharedString,
    pub icon_type: SharedString,
    pub notification_type: SharedString,
    pub wrap_notification_title: bool,
    pub is_group_by_date: bool,
    pub owner_avatar_url: SharedString,
    pub has_broken_avatar_source: bool,
    pub owner_type: SharedString,
    pub full_name: SharedString,
    pub open_repository: Action,
    pub show_number: bool,
    pub identifier: SharedString,
    pub parts: Vec<NotificationTitlePart>,
    pub display_title: SharedString,
    pub has_user: bool,
    pub user_avatar_url: SharedString,
    pub notification_footer_has_broken_avatar_source: bool,
    pub user_type: SharedString,
    pub open_user_profile: Action,
    pub notification_user: SharedString,
    pub avatar_with_fallback_has_broken_avatar_source: bool,
    pub default_user_icon: SharedString,
    pub default_user_type: SharedString,
    pub code: SharedString,
    pub reason_title: SharedString,
    pub reason_description: SharedString,
    pub updated_at: SharedString,
    pub show_pills: bool,
    pub metric: f32,
    pub has_issue_type: bool,
    pub issue_type_color: SharedString,
    pub notification_subject_issue_type_name: Option<AnyElement>,
    pub notification_subject_issue_type_name_text: SharedString,
    pub has_parent_issue: bool,
    pub number: f32,
    pub handle_click: Action,
    pub parent_issue_title: SharedString,
    pub sub_issue_progress_total: f32,
    pub has_sub_issue_progress: bool,
    pub completed: f32,
    pub svg: Option<AnyElement>,
    pub percent_completed: f32,
    pub is_stacked: bool,
    pub stack_position: f32,
    pub stack_depth: f32,
    pub linked_issues_length: f32,
    pub open_external_link: Action,
    pub issues: SharedString,
    pub has_milestone: bool,
    pub milestone_state: SharedString,
    pub milestone_title: SharedString,
    pub checks_total: f32,
    pub checks_state: SharedString,
    pub passed: f32,
    pub description: SharedString,
    pub comment_count: f32,
    pub reactions_count: f32,
    pub label_group: Option<AnyElement>,
    pub labels_length: f32,
    pub issue_fields_length: f32,
    pub field_tokens_length: f32,
    pub props_contents_type: SharedString,
    pub count: f32,
    pub label_group_2: Option<AnyElement>,
    pub count_2: f32,
    pub hidden_pills_length: f32,
    pub set_is_overflow_open: Action,
    pub action_notification_interaction: Action,
    pub feedback: SharedString,
    pub action: SharedString,
    pub action_mark_as_read: Action,
    pub error_type: bool,
    pub has_error_details: bool,
    pub error: bool,
    pub error_details_title: SharedString,
    pub error_title: SharedString,
    pub description_text: SharedString,
    pub is_mark_as_done_feature_supported: bool,
    pub action_mark_as_done: Action,
    pub is_unsubscribe_thread_supported: bool,
    pub action_unsubscribe_from_thread: Action,
    pub copy_link: Action,
}

impl RenderOnce for NotificationRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let is_notification_read = !self.unread;
        let failure_tooltip =
            if (self.error_type && self.has_error_details) || (!self.error_type && self.error) {
                SharedString::from(format!(
                    "{}: {} You can also try opening this notification in your browser.",
                    if self.error_type {
                        self.error_details_title
                    } else {
                        self.error_title
                    },
                    self.description_text
                ))
            } else {
                SharedString::from("")
            };
        div().id(self.id).child(
            ExitCollapse {
                is_exiting: self.is_animating_exit,
                ..Default::default()
            }
            .child(
                div()
                    .id("notification-row-3")
                    .group("group")
                    .relative()
                    .min_w_0()
                    .min_h_0()
                    .pl(px(11.))
                    .pr_1()
                    .py(px(3.))
                    .border_b_1()
                    .border_color(theme.border_color_disabled)
                    .text_color(theme.fg_color_default)
                    .hover(|style| style.bg(theme.control_bg_color_hover))
                    .when(is_notification_read, |this| this.opacity(0.5))
                    .on_mouse_down(MouseButton::Right, self.copy_link.on_mouse_down())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("notification-row")
                                    .text_center()
                                    .cursor_pointer()
                                    .when(!self.notification_type.is_empty(), |this| {
                                        this.tooltip(hint(self.notification_type.clone()))
                                    })
                                    .child(
                                        icon(self.icon_type)
                                            .map(|this| match self.icon_color.as_ref() {
                                                "text-gitify-icon-muted" => {
                                                    this.text_color(theme.fg_color_muted)
                                                }
                                                "text-gitify-icon-open" => {
                                                    this.text_color(theme.gitify_icon_open)
                                                }
                                                "text-gitify-icon-done" => {
                                                    this.text_color(theme.gitify_icon_done)
                                                }
                                                "text-gitify-icon-closed" => {
                                                    this.text_color(theme.gitify_icon_closed)
                                                }
                                                "text-gitify-icon-attention" => {
                                                    this.text_color(theme.gitify_icon_attention)
                                                }
                                                _ => this,
                                            })
                                            .size(px(18.)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("action-notification-interaction")
                                    .flex()
                                    .flex_col()
                                    .items_stretch()
                                    .w_full()
                                    .min_w_0()
                                    .text_size(px(14.))
                                    .line_height(relative(1.4286))
                                    .cursor_pointer()
                                    .when(!self.wrap_notification_title, |this| this.truncate())
                                    .on_click(self.action_notification_interaction.on_click())
                                    .child(NotificationHeader {
                                        id: "notification-header".into(),
                                        is_group_by_date: self.is_group_by_date,
                                        avatar_url: self.owner_avatar_url,
                                        has_broken_avatar_source: self.has_broken_avatar_source,
                                        kind: self.owner_type,
                                        full_name: self.full_name,
                                        open_repository: self.open_repository,
                                        show_number: self.show_number,
                                        identifier: self.identifier.clone(),
                                    })
                                    .child(
                                        div()
                                            .id("notification-row-2")
                                            .flex()
                                            .items_start()
                                            .justify_between()
                                            .gap_2()
                                            .mb_0p5()
                                            .when(!self.wrap_notification_title, |this| {
                                                this.truncate()
                                            })
                                            .when(!self.display_title.is_empty(), |this| {
                                                this.tooltip(hint(self.display_title.clone()))
                                            })
                                            .child(NotificationTitle {
                                                wrap_notification_title: self
                                                    .wrap_notification_title,
                                                parts: self.parts,
                                            })
                                            .child(
                                                div()
                                                    .ml_auto()
                                                    .mr_2()
                                                    .text_size(px(10.))
                                                    .opacity(0.5)
                                                    .group_hover("group", |style| style.invisible())
                                                    .when(
                                                        self.is_group_by_date || !self.show_number,
                                                        |this| this.hidden(),
                                                    )
                                                    .child(self.identifier.clone()),
                                            ),
                                    )
                                    .child(NotificationFooter {
                                        id: "notification-footer".into(),
                                        has_user: self.has_user,
                                        avatar_url: self.user_avatar_url,
                                        has_broken_avatar_source: self
                                            .notification_footer_has_broken_avatar_source,
                                        kind: self.user_type,
                                        open_user_profile: self.open_user_profile,
                                        notification_user: self.notification_user,
                                        avatar_with_fallback_has_broken_avatar_source: self
                                            .avatar_with_fallback_has_broken_avatar_source,
                                        default_user_icon: self.default_user_icon,
                                        default_user_type: self.default_user_type,
                                        code: self.code,
                                        reason_title: self.reason_title,
                                        reason_description: self.reason_description,
                                        updated_at: self.updated_at,
                                        show_pills: self.show_pills,
                                        metric: self.metric,
                                        has_issue_type: self.has_issue_type,
                                        color: self.issue_type_color,
                                        notification_subject_issue_type_name: self
                                            .notification_subject_issue_type_name,
                                        notification_subject_issue_type_name_text: self
                                            .notification_subject_issue_type_name_text,
                                        has_parent_issue: self.has_parent_issue,
                                        number: self.number,
                                        handle_click: self.handle_click,
                                        parent_issue_title: self.parent_issue_title,
                                        sub_issue_progress_total: self.sub_issue_progress_total,
                                        has_sub_issue_progress: self.has_sub_issue_progress,
                                        completed: self.completed,
                                        svg: self.svg,
                                        percent_completed: self.percent_completed,
                                        is_stacked: self.is_stacked,
                                        stack_position: self.stack_position,
                                        stack_depth: self.stack_depth,
                                        linked_issues_length: self.linked_issues_length,
                                        open_external_link: self.open_external_link,
                                        issues: self.issues,
                                        has_milestone: self.has_milestone,
                                        milestone_state: self.milestone_state,
                                        milestone_title: self.milestone_title,
                                        checks_total: self.checks_total,
                                        checks_state: self.checks_state,
                                        passed: self.passed,
                                        description: self.description,
                                        comment_count: self.comment_count,
                                        reactions_count: self.reactions_count,
                                        label_group: self.label_group,
                                        labels_length: self.labels_length,
                                        issue_fields_length: self.issue_fields_length,
                                        field_tokens_length: self.field_tokens_length,
                                        props_contents_type: self.props_contents_type,
                                        count: self.count,
                                        label_group_2: self.label_group_2,
                                        count_2: self.count_2,
                                        hidden_pills_length: self.hidden_pills_length,
                                        set_is_overflow_open: self.set_is_overflow_open,
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!self.feedback.is_empty(), |this| {
                                this.child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .border_1()
                                        .border_color(theme.border_color_default)
                                        .rounded(px(4.))
                                        .bg(theme.bg_color_disabled)
                                        .text_size(px(12.))
                                        .line_height(relative(1.3333))
                                        .shadow(vec![
                                            BoxShadow {
                                                color: theme.shadow_2,
                                                offset: point(px(0.), px(1.)),
                                                blur_radius: px(3.),
                                                spread_radius: px(0.),
                                                inset: false,
                                            },
                                            BoxShadow {
                                                color: theme.shadow_2,
                                                offset: point(px(0.), px(1.)),
                                                blur_radius: px(2.),
                                                spread_radius: px(-1.),
                                                inset: false,
                                            },
                                        ])
                                        .child(self.feedback.clone()),
                                )
                            }),
                    )
                    .when(!self.is_animating_exit, |this| {
                        this.child(
                            HoverGroup {
                                bg_color: "group-hover:bg-gitify-notification-hover".into(),
                                full_height: true,
                                ..Default::default()
                            }
                            .child(HoverButton {
                                id: "hover-button".into(),
                                enabled: !is_notification_read,
                                variant: if self.action == "markAsRead" {
                                    SharedString::from("danger")
                                } else {
                                    SharedString::from("invisible")
                                },
                                icon: "icons/read.svg".into(),
                                action: self.action_mark_as_read,
                                label: if self.action == "markAsRead" {
                                    if !failure_tooltip.is_empty() {
                                        failure_tooltip.clone()
                                    } else {
                                        SharedString::from("Mark as read")
                                    }
                                } else {
                                    SharedString::from("Mark as read")
                                },
                            })
                            .child(HoverButton {
                                id: "hover-button-2".into(),
                                enabled: self.is_mark_as_done_feature_supported && self.unread,
                                variant: if self.action == "markAsDone" {
                                    SharedString::from("danger")
                                } else {
                                    SharedString::from("invisible")
                                },
                                icon: "icons/check.svg".into(),
                                action: self.action_mark_as_done,
                                label: if self.action == "markAsDone" {
                                    if !failure_tooltip.is_empty() {
                                        failure_tooltip.clone()
                                    } else {
                                        SharedString::from("Mark as done")
                                    }
                                } else {
                                    SharedString::from("Mark as done")
                                },
                            })
                            .child(HoverButton {
                                id: "hover-button-3".into(),
                                enabled: self.is_unsubscribe_thread_supported,
                                variant: if self.action == "unsubscribe" {
                                    SharedString::from("danger")
                                } else {
                                    SharedString::from("invisible")
                                },
                                icon: "icons/bell-slash.svg".into(),
                                action: self.action_unsubscribe_from_thread,
                                label: if self.action == "unsubscribe" {
                                    if !failure_tooltip.is_empty() {
                                        failure_tooltip.clone()
                                    } else {
                                        SharedString::from("Unsubscribe from thread")
                                    }
                                } else {
                                    SharedString::from("Unsubscribe from thread")
                                },
                            }),
                        )
                    }),
            ),
        )
    }
}
