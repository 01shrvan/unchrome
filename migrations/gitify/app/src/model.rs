use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubjectType {
    AgentSessionThread,
    CheckSuite,
    Commit,
    Discussion,
    Issue,
    PullRequest,
    Release,
    RepositoryDependabotAlertsThread,
    WorkflowRun,
}

impl SubjectType {
    pub const ALL: [SubjectType; 9] = [
        SubjectType::AgentSessionThread,
        SubjectType::CheckSuite,
        SubjectType::Commit,
        SubjectType::RepositoryDependabotAlertsThread,
        SubjectType::Discussion,
        SubjectType::Issue,
        SubjectType::PullRequest,
        SubjectType::Release,
        SubjectType::WorkflowRun,
    ];

    pub fn title(self) -> &'static str {
        match self {
            SubjectType::AgentSessionThread => "Agent Session Thread",
            SubjectType::CheckSuite => "Check Suite",
            SubjectType::Commit => "Commit",
            SubjectType::Discussion => "Discussion",
            SubjectType::Issue => "Issue",
            SubjectType::PullRequest => "Pull Request",
            SubjectType::Release => "Release",
            SubjectType::RepositoryDependabotAlertsThread => "Dependabot Alert",
            SubjectType::WorkflowRun => "Workflow Run",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum State {
    Draft,
    Open,
    Reopened,
    Merged,
    MergeQueue,
    Closed,
    Completed,
    NotPlanned,
}

impl State {
    pub fn title(self) -> &'static str {
        match self {
            State::Draft => "Draft",
            State::Open => "Open",
            State::Reopened => "Reopened",
            State::Merged => "Merged",
            State::MergeQueue => "Merge Queue",
            State::Closed => "Closed",
            State::Completed => "Completed",
            State::NotPlanned => "Not Planned",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UserType {
    User,
    Bot,
    Organization,
}

impl UserType {
    pub const ALL: [UserType; 3] = [UserType::Bot, UserType::Organization, UserType::User];

    pub fn title(self) -> &'static str {
        match self {
            UserType::User => "User",
            UserType::Bot => "Bot",
            UserType::Organization => "Organization",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reason {
    ApprovalRequested,
    Assign,
    Author,
    CiActivity,
    Comment,
    Manual,
    Mention,
    ReviewRequested,
    SecurityAlert,
    StateChange,
    Subscribed,
    TeamMention,
}

impl Reason {
    pub const ALL: [Reason; 12] = [
        Reason::ApprovalRequested,
        Reason::Assign,
        Reason::Author,
        Reason::Comment,
        Reason::Mention,
        Reason::ReviewRequested,
        Reason::SecurityAlert,
        Reason::StateChange,
        Reason::TeamMention,
        Reason::Manual,
        Reason::Subscribed,
        Reason::CiActivity,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Reason::ApprovalRequested => "Approval Requested",
            Reason::Assign => "Assigned",
            Reason::Author => "Authored",
            Reason::CiActivity => "Workflow Run Completed",
            Reason::Comment => "Commented",
            Reason::Manual => "Updated",
            Reason::Mention => "Mentioned",
            Reason::ReviewRequested => "Review Requested",
            Reason::SecurityAlert => "Security Alert Received",
            Reason::StateChange => "State Changed",
            Reason::Subscribed => "Updated",
            Reason::TeamMention => "Team Mentioned",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Reason::ApprovalRequested => "You were requested to review and approve a deployment.",
            Reason::Assign => "You were assigned to the issue.",
            Reason::Author => "You created the thread.",
            Reason::CiActivity => {
                "A GitHub Actions workflow run was triggered for your repository."
            }
            Reason::Comment => "You commented on the thread.",
            Reason::Manual => "You subscribed to the thread.",
            Reason::Mention => "You were specifically @mentioned in the content.",
            Reason::ReviewRequested => "You were asked to review a pull request.",
            Reason::SecurityAlert => {
                "GitHub discovered a security vulnerability in your repository."
            }
            Reason::StateChange => "You changed the thread state.",
            Reason::Subscribed => "You're watching the repository.",
            Reason::TeamMention => "You were on a team that was mentioned.",
        }
    }

    pub fn is_generic_update(self) -> bool {
        matches!(self, Reason::Subscribed | Reason::Manual)
    }

    pub fn is_participating(self) -> bool {
        !matches!(self, Reason::Subscribed | Reason::CiActivity)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub login: &'static str,
    pub host: &'static str,
    pub avatar: &'static str,
    pub user_id: u32,
}

impl Account {
    pub fn key(&self) -> String {
        format!("{}@{}", self.login, self.host)
    }

    pub fn url(&self, path: &str) -> String {
        format!("https://{}/{path}", self.host)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    pub login: &'static str,
    pub kind: UserType,
    pub avatar: Option<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    pub linked_issues: Vec<u32>,
    pub reactions: u32,
    pub approved_by: Vec<&'static str>,
    pub changes_requested_by: Vec<&'static str>,
    pub comments: u32,
    pub labels: Vec<&'static str>,
    pub milestone: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub id: String,
    pub account: usize,
    pub repository: String,
    pub repository_avatar: &'static str,
    pub title: String,
    pub kind: SubjectType,
    pub state: Option<State>,
    pub reference: Option<String>,
    pub path: String,
    pub reason: Reason,
    pub author: Option<User>,
    pub commenter: Option<User>,
    pub metrics: Metrics,
    pub updated_at: i64,
    pub unread: bool,
}

impl Notification {
    pub fn organization(&self) -> &str {
        self.repository.split('/').next().unwrap_or_default()
    }

    pub fn user(&self) -> Option<&User> {
        self.commenter.as_ref().or(self.author.as_ref())
    }

    pub fn type_label(&self) -> String {
        match self.state {
            Some(state) => format!("{} {}", state.title(), self.kind.title()),
            None => self.kind.title().to_string(),
        }
    }

    pub fn without_details(mut self) -> Self {
        self.state = None;
        self.reference = None;
        self.author = None;
        self.commenter = None;
        self.metrics = Metrics::default();
        self
    }
}
