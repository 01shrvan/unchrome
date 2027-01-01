use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div, px, relative};

use super::avatar_with_fallback::AvatarWithFallback;
use super::metric_group::MetricGroup;
use super::support::{Action, hint};

#[derive(Default, IntoElement)]
pub struct NotificationFooter {
    pub id: SharedString,
    pub has_user: bool,
    pub avatar_url: SharedString,
    pub has_broken_avatar_source: bool,
    pub kind: SharedString,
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
    pub color: SharedString,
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
}

impl RenderOnce for NotificationFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let user_label = if self.has_user {
            self.notification_user
        } else {
            SharedString::from("")
        };
        let generic_update = self.code == "subscribed" || self.code == "manual";
        div().id(self.id).pr(px(88.)).child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(px(12.))
                .line_height(relative(1.3333))
                .opacity(0.8)
                .when_else(
                    self.has_user,
                    |this| {
                        this.child(
                            div()
                                .id("view-profile")
                                .text_center()
                                .cursor_pointer()
                                .on_click(self.open_user_profile.on_click_only())
                                .when(!user_label.is_empty(), |this| {
                                    this.tooltip(hint(user_label))
                                })
                                .child(AvatarWithFallback {
                                    id: "avatar-with-fallback".into(),
                                    src: self.avatar_url,
                                    has_broken_avatar_source: self.has_broken_avatar_source,
                                    size: 14.,
                                    user_type: self.kind,
                                    ..Default::default()
                                }),
                        )
                    },
                    |this| {
                        this.child(AvatarWithFallback {
                            id: "avatar-with-fallback-2".into(),
                            has_broken_avatar_source: self
                                .avatar_with_fallback_has_broken_avatar_source,
                            size: 14.,
                            icon: self.default_user_icon,
                            user_type: self.default_user_type,
                            ..Default::default()
                        })
                    },
                )
                .when(!generic_update, |this| {
                    this.child(
                        div()
                            .id("notification-footer")
                            .when(!self.reason_description.is_empty(), |this| {
                                this.tooltip(hint(self.reason_description.clone()))
                            })
                            .child(self.reason_title.clone()),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_stretch()
                        .when(!generic_update, |this| this.child(div().pr_1().child("·")))
                        .child(
                            div()
                                .id("notification-footer-2")
                                .pr_1()
                                .when(generic_update, |this| {
                                    this.when(!self.reason_description.is_empty(), |this| {
                                        this.tooltip(hint(self.reason_description.clone()))
                                    })
                                })
                                .child(if generic_update {
                                    self.reason_title.clone()
                                } else {
                                    SharedString::from("Updated")
                                }),
                        )
                        .child(self.updated_at),
                )
                .child(MetricGroup {
                    id: "metric-group".into(),
                    show_pills: self.show_pills,
                    metric: self.metric,
                    has_issue_type: self.has_issue_type,
                    color: self.color,
                    notification_subject_issue_type_name: self.notification_subject_issue_type_name,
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
        )
    }
}
