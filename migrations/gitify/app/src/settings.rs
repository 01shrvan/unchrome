use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

use crate::filters::Filters;

pub const MIN_FETCH_MINUTES: u32 = 1;
pub const MAX_FETCH_MINUTES: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupBy {
    Repository,
    Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    FetchAll,
    FetchRead,
    StickyHeaders,
    AccountHeader,
    WrapTitle,
    ShowReference,
    DelayRemoval,
    Participating,
    Detailed,
    ShowMetrics,
    DoneOnOpen,
    DoneOnUnsubscribe,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub group_by: GroupBy,
    pub fetch_minutes: u32,
    pub fetch_all: bool,
    pub fetch_read: bool,
    pub sticky_headers: bool,
    pub account_header: bool,
    pub wrap_title: bool,
    pub show_reference: bool,
    pub delay_removal: bool,
    pub participating: bool,
    pub detailed: bool,
    pub show_metrics: bool,
    pub done_on_open: bool,
    pub done_on_unsubscribe: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: ThemeChoice::System,
            group_by: GroupBy::Repository,
            fetch_minutes: 1,
            fetch_all: true,
            fetch_read: false,
            sticky_headers: true,
            account_header: false,
            wrap_title: false,
            show_reference: true,
            delay_removal: false,
            participating: false,
            detailed: true,
            show_metrics: true,
            done_on_open: false,
            done_on_unsubscribe: false,
        }
    }
}

impl Settings {
    pub fn toggle_mut(&mut self, toggle: Toggle) -> &mut bool {
        match toggle {
            Toggle::FetchAll => &mut self.fetch_all,
            Toggle::FetchRead => &mut self.fetch_read,
            Toggle::StickyHeaders => &mut self.sticky_headers,
            Toggle::AccountHeader => &mut self.account_header,
            Toggle::WrapTitle => &mut self.wrap_title,
            Toggle::ShowReference => &mut self.show_reference,
            Toggle::DelayRemoval => &mut self.delay_removal,
            Toggle::Participating => &mut self.participating,
            Toggle::Detailed => &mut self.detailed,
            Toggle::ShowMetrics => &mut self.show_metrics,
            Toggle::DoneOnOpen => &mut self.done_on_open,
            Toggle::DoneOnUnsubscribe => &mut self.done_on_unsubscribe,
        }
    }

    pub fn is_on(&self, toggle: Toggle) -> bool {
        *self.clone().toggle_mut(toggle)
    }

    pub fn change_fetch_minutes(&mut self, change: i32) {
        self.fetch_minutes = self
            .fetch_minutes
            .saturating_add_signed(change)
            .clamp(MIN_FETCH_MINUTES, MAX_FETCH_MINUTES);
    }

    pub fn removes_after_action(&self) -> bool {
        !self.delay_removal && !self.fetch_read
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub settings: Settings,
    pub filters: Filters,
}

#[derive(Clone, Debug)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> Self {
        SettingsFile { path }
    }

    pub fn default_path() -> PathBuf {
        if let Some(path) = std::env::var_os("GITIFY_NATIVE_SETTINGS") {
            return PathBuf::from(path);
        }
        let folder = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
        folder.join("gitify-native").join("settings.json")
    }

    pub fn load(&self) -> Saved {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Saved::default();
        };

        match serde_json::from_str::<Saved>(&text) {
            Ok(mut saved) => {
                saved.settings.change_fetch_minutes(0);
                saved
            }
            Err(_) => {
                let broken = self.path.with_extension("broken.json");
                if let Err(error) = fs::rename(&self.path, broken) {
                    eprintln!("could not set aside the broken settings file: {error}");
                }
                Saved::default()
            }
        }
    }

    pub fn save(&self, saved: &Saved) -> Result<()> {
        let folder = self.path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(folder).context("could not create the settings folder")?;

        let draft = self.path.with_extension("draft.json");
        fs::write(&draft, serde_json::to_string_pretty(saved)?)
            .context("could not write the settings")?;
        fs::rename(&draft, &self.path).context("could not replace the settings file")
    }
}
