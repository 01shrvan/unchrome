use serde::{Deserialize, Serialize};

use crate::model::{Notification, Reason, State, SubjectType, UserType};
use crate::search::SearchToken;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StateGroup {
    Draft,
    Open,
    Merged,
    Closed,
    Other,
}

impl StateGroup {
    pub const ALL: [StateGroup; 5] = [
        StateGroup::Closed,
        StateGroup::Draft,
        StateGroup::Merged,
        StateGroup::Open,
        StateGroup::Other,
    ];

    pub fn title(self) -> &'static str {
        match self {
            StateGroup::Draft => "Draft",
            StateGroup::Open => "Open",
            StateGroup::Merged => "Merged",
            StateGroup::Closed => "Closed",
            StateGroup::Other => "Other",
        }
    }

    fn of(state: Option<State>) -> StateGroup {
        match state {
            Some(State::Open | State::Reopened) => StateGroup::Open,
            Some(State::Closed | State::Completed | State::NotPlanned) => StateGroup::Closed,
            Some(State::Merged) => StateGroup::Merged,
            Some(State::Draft) => StateGroup::Draft,
            Some(State::MergeQueue) | None => StateGroup::Other,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserGroup {
    Known(UserType),
    Other,
}

impl UserGroup {
    fn of(notification: &Notification) -> UserGroup {
        match &notification.author {
            Some(author) => UserGroup::Known(author.kind),
            None => UserGroup::Other,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    User(UserGroup),
    Subject(SubjectType),
    State(StateGroup),
    Reason(Reason),
}

impl Choice {
    pub fn title(self) -> &'static str {
        match self {
            Choice::User(UserGroup::Known(kind)) => kind.title(),
            Choice::User(UserGroup::Other) => "Other",
            Choice::Subject(kind) => kind.title(),
            Choice::State(state) => state.title(),
            Choice::Reason(reason) => reason.title(),
        }
    }

    pub fn needs_details(self) -> bool {
        matches!(self, Choice::User(_) | Choice::State(_))
    }

    pub fn matches(self, notification: &Notification) -> bool {
        match self {
            Choice::User(group) => UserGroup::of(notification) == group,
            Choice::Subject(kind) => notification.kind == kind,
            Choice::State(group) => StateGroup::of(notification.state) == group,
            Choice::Reason(reason) => notification.reason == reason,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filters {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub users: Vec<UserGroup>,
    pub subjects: Vec<SubjectType>,
    pub states: Vec<StateGroup>,
    pub reasons: Vec<Reason>,
}

impl Filters {
    pub fn is_active(&self) -> bool {
        *self != Filters::default()
    }

    pub fn has(&self, choice: Choice) -> bool {
        match choice {
            Choice::User(group) => self.users.contains(&group),
            Choice::Subject(kind) => self.subjects.contains(&kind),
            Choice::State(group) => self.states.contains(&group),
            Choice::Reason(reason) => self.reasons.contains(&reason),
        }
    }

    pub fn toggle(&mut self, choice: Choice) {
        match choice {
            Choice::User(group) => toggle(&mut self.users, group),
            Choice::Subject(kind) => toggle(&mut self.subjects, kind),
            Choice::State(group) => toggle(&mut self.states, group),
            Choice::Reason(reason) => toggle(&mut self.reasons, reason),
        }
    }

    pub fn allows(&self, notification: &Notification, detailed: bool) -> bool {
        self.allows_search(notification, detailed)
            && any_or_empty(&self.subjects, |kind| notification.kind == *kind)
            && any_or_empty(&self.reasons, |reason| notification.reason == *reason)
            && (!detailed || self.allows_details(notification))
    }

    fn allows_details(&self, notification: &Notification) -> bool {
        any_or_empty(&self.users, |group| UserGroup::of(notification) == *group)
            && any_or_empty(&self.states, |group| {
                StateGroup::of(notification.state) == *group
            })
    }

    fn allows_search(&self, notification: &Notification, detailed: bool) -> bool {
        let include = parse_tokens(&self.include, detailed);
        let exclude = parse_tokens(&self.exclude, detailed);

        let included = include.iter().all(|token| {
            include
                .iter()
                .filter(|other| other.qualifier == token.qualifier)
                .any(|other| other.matches(notification))
        });

        included && !exclude.iter().any(|token| token.matches(notification))
    }
}

fn parse_tokens(tokens: &[String], detailed: bool) -> Vec<SearchToken> {
    tokens
        .iter()
        .filter_map(|token| SearchToken::parse(token))
        .filter(|token| detailed || !token.qualifier.needs_details())
        .collect()
}

fn any_or_empty<T>(items: &[T], matches: impl Fn(&T) -> bool) -> bool {
    items.is_empty() || items.iter().any(matches)
}

fn toggle<T: PartialEq>(items: &mut Vec<T>, item: T) {
    match items.iter().position(|existing| *existing == item) {
        Some(index) => {
            items.remove(index);
        }
        None => items.push(item),
    }
}
