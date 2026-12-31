use crate::model::{Account, Metrics, Notification, Reason, State, SubjectType, User, UserType};
use crate::time::DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Sample,
    Reference,
    Many,
    Empty,
    Offline,
    Failing,
}

impl Scenario {
    pub fn named(name: &str) -> Option<Scenario> {
        match name {
            "sample" => Some(Scenario::Sample),
            "reference" => Some(Scenario::Reference),
            "many" => Some(Scenario::Many),
            "empty" => Some(Scenario::Empty),
            "offline" => Some(Scenario::Offline),
            "failing" => Some(Scenario::Failing),
            _ => None,
        }
    }
}

const REFERENCE_TIME: i64 = 1_495_302_717;
const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;

pub fn accounts(scenario: Scenario) -> Vec<Account> {
    let cloud = Account {
        login: "octocat",
        host: "github.com",
        avatar: "octocat",
        user_id: 1,
    };
    let enterprise = Account {
        login: "octocat",
        host: "github.gitify.io",
        avatar: "octocat",
        user_id: 2,
    };

    match scenario {
        Scenario::Sample | Scenario::Failing => vec![cloud, enterprise],
        _ => vec![cloud],
    }
}

pub fn notifications(scenario: Scenario, now: i64) -> Vec<Notification> {
    match scenario {
        Scenario::Sample | Scenario::Failing => sample(now),
        Scenario::Reference => reference(),
        Scenario::Many => many(now),
        Scenario::Empty | Scenario::Offline => Vec::new(),
    }
}

fn user(login: &'static str, kind: UserType, avatar: &'static str) -> Option<User> {
    Some(User {
        login,
        kind,
        avatar: Some(avatar),
    })
}

fn issue(id: &str, title: &str, number: u32, reason: Reason, updated_at: i64) -> Notification {
    Notification {
        id: id.to_string(),
        account: 0,
        repository: "gitify-app/notifications-test".to_string(),
        repository_avatar: "gitify-app",
        title: title.to_string(),
        kind: SubjectType::Issue,
        state: Some(State::Open),
        reference: Some(format!("#{number}")),
        path: format!("issues/{number}"),
        reason,
        author: None,
        commenter: None,
        metrics: Metrics::default(),
        updated_at,
        unread: true,
    }
}

fn reference() -> Vec<Notification> {
    vec![
        Notification {
            author: user("monalisa", UserType::User, "monalisa"),
            metrics: Metrics {
                approved_by: vec!["octocat"],
                changes_requested_by: vec!["gitify-app"],
                ..Metrics::default()
            },
            ..issue(
                "1",
                "I am a robot and this is a test!",
                123,
                Reason::Subscribed,
                REFERENCE_TIME,
            )
        },
        issue("2", "Improve the UI", 456, Reason::Author, REFERENCE_TIME),
    ]
}

fn sample(now: i64) -> Vec<Notification> {
    let mut list = vec![
        Notification {
            author: user("robot", UserType::Bot, "robot"),
            metrics: Metrics {
                linked_issues: vec![98],
                reactions: 4,
                comments: 12,
                labels: vec!["bug", "windows"],
                ..Metrics::default()
            },
            ..issue(
                "1",
                "I am a robot and this is a test!",
                123,
                Reason::Subscribed,
                now - 4 * MINUTE,
            )
        },
        issue(
            "2",
            "Improve the UI",
            456,
            Reason::Author,
            now - 38 * MINUTE,
        ),
        Notification {
            kind: SubjectType::PullRequest,
            path: "pull/789".to_string(),
            author: user("monalisa", UserType::User, "monalisa"),
            metrics: Metrics {
                approved_by: vec!["octocat"],
                changes_requested_by: vec!["robot"],
                comments: 3,
                milestone: Some("8.5.0"),
                ..Metrics::default()
            },
            ..issue(
                "3",
                "Move `useNotifications` polling out of the render path and keep the list steady while it refreshes",
                789,
                Reason::ReviewRequested,
                now - 2 * HOUR,
            )
        },
        Notification {
            kind: SubjectType::Discussion,
            path: "discussions/612".to_string(),
            state: None,
            commenter: user("monalisa", UserType::User, "monalisa"),
            metrics: Metrics {
                comments: 27,
                reactions: 9,
                ..Metrics::default()
            },
            ..issue(
                "4",
                "Which filters do you use every day?",
                612,
                Reason::Mention,
                now - 5 * HOUR,
            )
        },
        Notification {
            kind: SubjectType::Commit,
            path: "commit/d2a86d8".to_string(),
            state: None,
            reference: Some("d2a86d8".to_string()),
            author: user("octocat", UserType::User, "octocat"),
            ..issue("5", "Fix the thing", 0, Reason::Author, now - 26 * HOUR)
        },
        Notification {
            kind: SubjectType::AgentSessionThread,
            path: "actions".to_string(),
            state: None,
            reference: None,
            ..issue(
                "6",
                "Analyzing and fixing GitHub Actions job failure",
                0,
                Reason::CiActivity,
                now - 2 * DAY,
            )
        },
    ];

    let enterprise = Notification {
        account: 1,
        repository: "myorg/notifications-test".to_string(),
        repository_avatar: "myorg",
        ..issue("7", "Bump Version", 123, Reason::StateChange, now - 3 * DAY)
    };
    list.push(Notification {
        kind: SubjectType::PullRequest,
        state: Some(State::Merged),
        path: "pull/123".to_string(),
        author: user("octocat", UserType::User, "octocat"),
        ..enterprise.clone()
    });
    list.push(Notification {
        id: "8".to_string(),
        title: "Release 0.0.1".to_string(),
        kind: SubjectType::Release,
        state: None,
        reference: Some("0.0.1".to_string()),
        path: "releases/tag/0.0.1".to_string(),
        reason: Reason::Subscribed,
        author: user("myorg", UserType::Organization, "myorg"),
        updated_at: now - 40 * DAY,
        ..enterprise.clone()
    });
    list.push(Notification {
        id: "9".to_string(),
        title: "Crash when the network drops".to_string(),
        state: Some(State::Closed),
        reference: Some("#118".to_string()),
        path: "issues/118".to_string(),
        reason: Reason::Assign,
        author: user("monalisa", UserType::User, "monalisa"),
        updated_at: now - 60 * DAY,
        ..enterprise
    });
    list
}

fn many(now: i64) -> Vec<Notification> {
    let originals = sample(now);
    (0..500)
        .map(|index| {
            let original = originals[index % originals.len()].clone();
            let repository = format!("octo-org/project-{:02}", index / 20 + 1);
            Notification {
                id: format!("many-{index}"),
                account: 0,
                repository,
                updated_at: now - index as i64 * 7 * MINUTE,
                ..original
            }
        })
        .collect()
}
