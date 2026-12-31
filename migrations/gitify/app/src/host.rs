use std::fmt;

use crate::model::{Account, Notification};
use crate::sample::{Scenario, accounts, notifications};
use crate::settings::Settings;

const PAGE_SIZE: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Read,
    Done,
    Unsubscribe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostError {
    Offline,
    Refused,
}

impl fmt::Display for HostError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostError::Offline => formatter.write_str("Your device is offline."),
            HostError::Refused => formatter.write_str("The server refused this action."),
        }
    }
}

#[derive(Clone, Debug)]
struct Thread {
    notification: Notification,
    done: bool,
    subscribed: bool,
}

#[derive(Clone, Debug)]
pub struct SampleHost {
    pub accounts: Vec<Account>,
    scenario: Scenario,
    threads: Vec<Thread>,
}

impl SampleHost {
    pub fn new(scenario: Scenario, now: i64) -> Self {
        let threads = notifications(scenario, now)
            .into_iter()
            .map(|notification| Thread {
                notification,
                done: false,
                subscribed: true,
            })
            .collect();

        SampleHost {
            accounts: accounts(scenario),
            scenario,
            threads,
        }
    }

    pub fn fetch(&self, settings: &Settings) -> Result<Vec<Notification>, HostError> {
        if self.scenario == Scenario::Offline {
            return Err(HostError::Offline);
        }

        let limit = if settings.fetch_all {
            usize::MAX
        } else {
            PAGE_SIZE
        };
        let found = self
            .threads
            .iter()
            .filter(|thread| settings.fetch_read || (thread.notification.unread && !thread.done))
            .map(|thread| thread.notification.clone())
            .filter(|notification| {
                !settings.participating || notification.reason.is_participating()
            })
            .take(limit)
            .map(|notification| {
                if settings.detailed {
                    notification
                } else {
                    notification.without_details()
                }
            })
            .collect();
        Ok(found)
    }

    pub fn act(&mut self, action: Action, id: &str) -> Result<(), HostError> {
        if self.scenario == Scenario::Failing {
            return Err(HostError::Refused);
        }

        let thread = self
            .threads
            .iter_mut()
            .find(|thread| thread.notification.id == id)
            .ok_or(HostError::Refused)?;

        match action {
            Action::Read => thread.notification.unread = false,
            Action::Done => {
                thread.notification.unread = false;
                thread.done = true;
            }
            Action::Unsubscribe => thread.subscribed = false,
        }
        Ok(())
    }

    pub fn is_subscribed(&self, id: &str) -> bool {
        self.threads
            .iter()
            .any(|thread| thread.notification.id == id && thread.subscribed)
    }

    pub fn is_done(&self, id: &str) -> bool {
        self.threads
            .iter()
            .any(|thread| thread.notification.id == id && thread.done)
    }
}
