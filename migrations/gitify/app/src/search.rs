use crate::model::Notification;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualifier {
    Author,
    Commenter,
    Org,
    Repo,
    Title,
}

impl Qualifier {
    pub const ALL: [Qualifier; 5] = [
        Qualifier::Author,
        Qualifier::Commenter,
        Qualifier::Org,
        Qualifier::Repo,
        Qualifier::Title,
    ];

    pub fn prefix(self) -> &'static str {
        match self {
            Qualifier::Author => "author:",
            Qualifier::Commenter => "commenter:",
            Qualifier::Org => "org:",
            Qualifier::Repo => "repo:",
            Qualifier::Title => "title:",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Qualifier::Author => "filter by thread author",
            Qualifier::Commenter => "filter by latest comment author",
            Qualifier::Org => "filter by organization owner",
            Qualifier::Repo => "filter by repository full name",
            Qualifier::Title => "filter by subject title",
        }
    }

    pub fn needs_details(self) -> bool {
        matches!(self, Qualifier::Author | Qualifier::Commenter)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchToken {
    pub qualifier: Qualifier,
    pub value: String,
}

impl SearchToken {
    pub fn parse(text: &str) -> Option<SearchToken> {
        let text = text.trim();
        let lower = text.to_ascii_lowercase();
        let qualifier = Qualifier::ALL
            .into_iter()
            .find(|qualifier| lower.starts_with(qualifier.prefix()))?;

        let mut value = text[qualifier.prefix().len()..].trim();
        if qualifier == Qualifier::Title {
            value = value.split_whitespace().next().unwrap_or_default();
        }
        if value.is_empty() {
            return None;
        }

        Some(SearchToken {
            qualifier,
            value: value.to_string(),
        })
    }

    pub fn text(&self) -> String {
        format!("{}{}", self.qualifier.prefix(), self.value)
    }

    pub fn matches(&self, notification: &Notification) -> bool {
        let value = self.value.to_lowercase();
        let same = |field: Option<&str>| field.is_some_and(|field| field.to_lowercase() == value);

        match self.qualifier {
            Qualifier::Author => same(notification.author.as_ref().map(|user| user.login)),
            Qualifier::Commenter => same(notification.commenter.as_ref().map(|user| user.login)),
            Qualifier::Org => same(Some(notification.organization())),
            Qualifier::Repo => same(Some(&notification.repository)),
            Qualifier::Title => notification.title.to_lowercase().contains(&value),
        }
    }
}

pub fn suggestions(text: &str, detailed: bool) -> Vec<Qualifier> {
    let text = text.trim().to_ascii_lowercase();
    Qualifier::ALL
        .into_iter()
        .filter(|qualifier| detailed || !qualifier.needs_details())
        .filter(|qualifier| qualifier.prefix().starts_with(&text))
        .collect()
}
