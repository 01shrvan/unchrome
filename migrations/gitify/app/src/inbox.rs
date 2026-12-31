use std::collections::{HashMap, HashSet};

use crate::filters::Filters;
use crate::host::Action;
use crate::model::Notification;
use crate::settings::{GroupBy, Settings};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Account {
        account: usize,
        count: usize,
    },
    Repository {
        account: usize,
        name: String,
        count: usize,
    },
    Row {
        id: String,
    },
    AllRead {
        account: usize,
    },
}

impl Item {
    pub fn is_same_place(&self, other: &Item) -> bool {
        match (self, other) {
            (Item::Account { account: a, .. }, Item::Account { account: b, .. }) => a == b,
            (
                Item::Repository {
                    account: a,
                    name: x,
                    ..
                },
                Item::Repository {
                    account: b,
                    name: y,
                    ..
                },
            ) => a == b && x == y,
            (Item::Row { id: a }, Item::Row { id: b }) => a == b,
            (Item::AllRead { account: a }, Item::AllRead { account: b }) => a == b,
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Inbox {
    pub notifications: Vec<Notification>,
    pub leaving: HashSet<String>,
    pub failed: HashMap<String, Action>,
    closed_accounts: HashSet<usize>,
    closed_repositories: HashSet<(usize, String)>,
}

impl Inbox {
    pub fn replace(&mut self, notifications: Vec<Notification>) {
        let ids: HashSet<&str> = notifications
            .iter()
            .map(|notification| notification.id.as_str())
            .collect();
        self.failed.retain(|id, _| ids.contains(id.as_str()));
        self.notifications = notifications;
    }

    pub fn find(&self, id: &str) -> Option<&Notification> {
        self.notifications
            .iter()
            .find(|notification| notification.id == id)
    }

    pub fn unread_count(&self, filters: &Filters, settings: &Settings) -> usize {
        self.shown(filters, settings)
            .filter(|notification| notification.unread)
            .count()
    }

    pub fn shown<'a>(
        &'a self,
        filters: &'a Filters,
        settings: &'a Settings,
    ) -> impl Iterator<Item = &'a Notification> {
        self.notifications
            .iter()
            .filter(|notification| filters.allows(notification, settings.detailed))
    }

    pub fn ids_in_repository(
        &self,
        account: usize,
        name: &str,
        filters: &Filters,
        settings: &Settings,
    ) -> Vec<String> {
        self.shown(filters, settings)
            .filter(|notification| {
                notification.account == account && notification.repository == name
            })
            .map(|notification| notification.id.clone())
            .collect()
    }

    pub fn finish(&mut self, id: &str, settings: &Settings) {
        self.failed.remove(id);
        self.leaving.remove(id);

        if settings.removes_after_action() {
            self.notifications
                .retain(|notification| notification.id != id);
        } else if let Some(notification) = self
            .notifications
            .iter_mut()
            .find(|notification| notification.id == id)
        {
            notification.unread = false;
        }
    }

    pub fn fail(&mut self, id: &str, action: Action) {
        self.leaving.remove(id);
        self.failed.insert(id.to_string(), action);
    }

    pub fn is_account_open(&self, account: usize) -> bool {
        !self.closed_accounts.contains(&account)
    }

    pub fn is_repository_open(&self, account: usize, name: &str) -> bool {
        !self
            .closed_repositories
            .contains(&(account, name.to_string()))
    }

    pub fn toggle_account(&mut self, account: usize) {
        if !self.closed_accounts.remove(&account) {
            self.closed_accounts.insert(account);
        }
    }

    pub fn toggle_repository(&mut self, account: usize, name: &str) {
        let key = (account, name.to_string());
        if !self.closed_repositories.remove(&key) {
            self.closed_repositories.insert(key);
        }
    }

    pub fn items(&self, accounts: usize, filters: &Filters, settings: &Settings) -> Vec<Item> {
        let shows_accounts = accounts > 1 || settings.account_header;
        let mut items = Vec::new();

        for account in 0..accounts {
            let shown: Vec<&Notification> = self
                .shown(filters, settings)
                .filter(|notification| notification.account == account)
                .collect();

            if shows_accounts {
                items.push(Item::Account {
                    account,
                    count: shown.len(),
                });
            }
            if shows_accounts && !self.is_account_open(account) {
                continue;
            }
            if shown.is_empty() {
                items.push(Item::AllRead { account });
            }

            match settings.group_by {
                GroupBy::Date => items.extend(shown.iter().map(|notification| row(notification))),
                GroupBy::Repository => self.push_repositories(&mut items, account, &shown),
            }
        }
        items
    }

    fn push_repositories(&self, items: &mut Vec<Item>, account: usize, shown: &[&Notification]) {
        let mut names: Vec<&str> = Vec::new();
        let mut groups: HashMap<&str, Vec<&Notification>> = HashMap::new();
        for notification in shown {
            let name = notification.repository.as_str();
            let group = groups.entry(name).or_default();
            if group.is_empty() {
                names.push(name);
            }
            group.push(notification);
        }

        for name in names {
            let group = &groups[name];
            items.push(Item::Repository {
                account,
                name: name.to_string(),
                count: group.len(),
            });
            if self.is_repository_open(account, name) {
                items.extend(group.iter().map(|notification| row(notification)));
            }
        }
    }
}

fn row(notification: &Notification) -> Item {
    Item::Row {
        id: notification.id.clone(),
    }
}
