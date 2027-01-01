use gpui::{App, Entity, SharedString};

use crate::Preview;
use crate::screens::notification_row::NotificationRow;
use crate::screens::notification_title::NotificationTitlePart;
use crate::screens::support::Action;

const OPEN: &str = "text-gitify-icon-open";

pub fn rows(preview: &Entity<Preview>) -> Vec<NotificationRow> {
    let action = |name: &'static str| report(preview, name);
    let row = |id: &'static str, number: &'static str, title: Vec<NotificationTitlePart>| NotificationRow {
        id: id.into(),
        unread: true,
        icon_color: OPEN.into(),
        icon_type: "icons/issue-opened.svg".into(),
        notification_type: "Open Issue".into(),
        show_number: true,
        show_pills: true,
        count_2: 99.,
        identifier: number.into(),
        display_title: title.iter().map(|part| part.content.as_ref()).collect::<String>().into(),
        parts: title,
        is_mark_as_done_feature_supported: true,
        is_unsubscribe_thread_supported: true,
        default_user_icon: "icons/feed-person.svg".into(),
        action_notification_interaction: action("open"),
        action_mark_as_read: action("mark as read"),
        action_mark_as_done: action("mark as done"),
        action_unsubscribe_from_thread: action("unsubscribe"),
        copy_link: action("copy link"),
        ..Default::default()
    };

    vec![
        NotificationRow {
            has_user: true,
            notification_user: "robot".into(),
            user_type: "Bot".into(),
            code: "subscribed".into(),
            reason_title: "Updated".into(),
            reason_description: "You are watching the repository.".into(),
            updated_at: "4 minutes ago".into(),
            linked_issues_length: 1.,
            issues: "#98".into(),
            comment_count: 12.,
            reactions_count: 4.,
            ..row("1", "123", plain("I am a robot and this is a test!"))
        },
        NotificationRow {
            unread: false,
            code: "author".into(),
            reason_title: "Authored".into(),
            reason_description: "You created the thread.".into(),
            updated_at: "38 minutes ago".into(),
            ..row("2", "456", plain("Improve the UI"))
        },
        NotificationRow {
            icon_type: "preview/git-pull-request.svg".into(),
            notification_type: "Open Pull Request".into(),
            has_user: true,
            notification_user: "monalisa".into(),
            user_type: "User".into(),
            code: "review_requested".into(),
            reason_title: "Review Requested".into(),
            reason_description: "Your review was requested.".into(),
            updated_at: "2 hours ago".into(),
            comment_count: 3.,
            has_milestone: true,
            milestone_title: "8.5.0".into(),
            milestone_state: "OPEN".into(),
            ..row(
                "3",
                "789",
                vec![
                    part("text", "Move "),
                    part("code", "useNotifications"),
                    part("text", " polling out of the render path and keep the list steady while it refreshes"),
                ],
            )
        },
    ]
}

fn plain(text: &'static str) -> Vec<NotificationTitlePart> {
    vec![part("text", text)]
}

fn part(kind: &'static str, content: &'static str) -> NotificationTitlePart {
    NotificationTitlePart {
        kind: kind.into(),
        content: content.into(),
    }
}

fn report(preview: &Entity<Preview>, name: &'static str) -> Action {
    let preview = preview.clone();
    Action::new(move |_, cx: &mut App| {
        preview.update(cx, |preview, cx| {
            preview.last_action = SharedString::from(name);
            cx.notify();
        });
    })
}
