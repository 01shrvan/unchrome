use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div};

use super::checks_pill::ChecksPill;
use super::comments_pill::CommentsPill;
use super::issue_types_pill::IssueTypesPill;
use super::labels_pill::LabelsPill;
use super::linked_issues_pill::LinkedIssuesPill;
use super::metric_pills::MetricPills;
use super::milestone_pill::MilestonePill;
use super::parent_pill::ParentPill;
use super::reactions_pill::ReactionsPill;
use super::stacked_prs_pill::StackedPrsPill;
use super::sub_issue_progress_pill::SubIssueProgressPill;
use super::support::Action;

#[derive(Default, IntoElement)]
pub struct MetricGroup {
    pub id: SharedString,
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

impl RenderOnce for MetricGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if !self.show_pills {
            div().hidden().into_any_element()
        } else {
            MetricPills {
                id: self.id,
                metric: self.metric,
                pills: {
                    let mut items: Vec<AnyElement> = Vec::new();
                    if self.has_issue_type {
                        items.push(
                            IssueTypesPill {
                                id: "issue-types-pill".into(),
                                has_issue_type: self.has_issue_type,
                                color: self.color,
                                issue_type_name: self.notification_subject_issue_type_name,
                                issue_type_name_text: self
                                    .notification_subject_issue_type_name_text,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.has_parent_issue {
                        items.push(
                            ParentPill {
                                id: "parent-pill".into(),
                                has_parent: self.has_parent_issue,
                                number: self.number,
                                handle_click: self.handle_click,
                                title: self.parent_issue_title,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.sub_issue_progress_total != 0. {
                        items.push(
                            SubIssueProgressPill {
                                id: "sub-issue-progress-pill".into(),
                                has_progress: self.has_sub_issue_progress,
                                total: self.sub_issue_progress_total,
                                completed: self.completed,
                                svg: self.svg,
                                percent_completed: self.percent_completed,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.is_stacked {
                        items.push(
                            StackedPrsPill {
                                id: "stacked-prs-pill".into(),
                                is_stacked: self.is_stacked,
                                stack_position: self.stack_position,
                                stack_depth: self.stack_depth,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.linked_issues_length != 0. {
                        items.push(
                            LinkedIssuesPill {
                                id: "linked-issues-pill".into(),
                                linked_issues_length: self.linked_issues_length,
                                open_external_link: self.open_external_link,
                                issues: self.issues,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.has_milestone {
                        items.push(
                            MilestonePill {
                                id: "milestone-pill".into(),
                                has_milestone: self.has_milestone,
                                state: self.milestone_state,
                                title: self.milestone_title,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.checks_total != 0. {
                        items.push(
                            ChecksPill {
                                id: "checks-pill".into(),
                                total: self.checks_total,
                                state: self.checks_state,
                                passed: self.passed,
                                description: self.description,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.comment_count != 0. {
                        items.push(
                            CommentsPill {
                                id: "comments-pill".into(),
                                comment_count: self.comment_count,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.reactions_count != 0. {
                        items.push(
                            ReactionsPill {
                                id: "reactions-pill".into(),
                                reactions_count: self.reactions_count,
                                label_group: self.label_group,
                            }
                            .into_any_element(),
                        );
                    }
                    if self.labels_length != 0. || self.issue_fields_length != 0. {
                        items.push(
                            LabelsPill {
                                id: "labels-pill".into(),
                                field_tokens_length: self.field_tokens_length,
                                props_contents_type: self.props_contents_type,
                                count: self.count,
                                label_group: self.label_group_2,
                                ..Default::default()
                            }
                            .into_any_element(),
                        );
                    }
                    items
                },
                count: self.count_2,
                hidden_pills_length: self.hidden_pills_length,
                set_is_overflow_open: self.set_is_overflow_open,
            }
            .into_any_element()
        }
    }
}
