use std::fs;

use gpui::TestAppContext;

use super::screen::{Screen, settings_path};
use crate::filters::{Choice, Filters};
use crate::model::SubjectType;
use crate::sample::Scenario;
use crate::settings::{GroupBy, Saved, Settings, SettingsFile, ThemeChoice, Toggle};

const ALL_TOGGLES: [Toggle; 12] = [
    Toggle::FetchAll,
    Toggle::FetchRead,
    Toggle::StickyHeaders,
    Toggle::AccountHeader,
    Toggle::WrapTitle,
    Toggle::ShowReference,
    Toggle::DelayRemoval,
    Toggle::Participating,
    Toggle::Detailed,
    Toggle::ShowMetrics,
    Toggle::DoneOnOpen,
    Toggle::DoneOnUnsubscribe,
];

#[gpui::test]
fn settings_and_filters_survive_a_restart(cx: &mut TestAppContext) {
    let path = settings_path();
    {
        let mut screen = Screen::open_with(Scenario::Sample, path.clone(), cx);
        screen.keys("s");
        screen.click("choice-Dark");
        screen.click("interval-more");
        screen.click("interval-more");
        screen.view.update(screen.cx, |view, cx| {
            view.change_settings(cx, |settings| settings.group_by = GroupBy::Date);
            view.toggle_setting(Toggle::ShowMetrics, cx);
            view.toggle_filter(Choice::Subject(SubjectType::Issue), cx);
        });
    }

    let mut screen = Screen::open_with(Scenario::Sample, path, cx);
    let settings = screen.read(|view| view.settings.clone());
    assert_eq!(settings.theme, ThemeChoice::Dark);
    assert_eq!(settings.fetch_minutes, 3);
    assert_eq!(settings.group_by, GroupBy::Date);
    assert!(!settings.show_metrics);
    assert_eq!(screen.shown(), ["1", "2", "9"]);
}

#[gpui::test]
fn every_switch_can_be_clicked(cx: &mut TestAppContext) {
    for toggle in ALL_TOGGLES {
        let name: &'static str = Box::leak(format!("{toggle:?}").into_boxed_str());
        let mut screen = Screen::open(Scenario::Reference, cx);
        let before = screen.read(|view| view.settings.is_on(toggle));
        screen.keys("s");

        screen.scroll_to_and_click(name);
        screen.wait(300);
        assert_eq!(
            screen.read(|view| view.settings.is_on(toggle)),
            !before,
            "{name}"
        );
    }
}

#[gpui::test]
fn the_interval_changes_how_often_it_refreshes(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("s");
    screen.click("interval-less");
    assert_eq!(screen.read(|view| view.settings.fetch_minutes), 1);
    screen.click("interval-more");
    assert_eq!(screen.read(|view| view.settings.fetch_minutes), 2);

    screen.wait(61_000);
    assert!(!screen.read(|view| view.is_fetching));
    screen.wait(59_100);
    assert!(screen.read(|view| view.is_fetching));

    screen.click("interval-reset");
    assert_eq!(screen.read(|view| view.settings.fetch_minutes), 1);
}

#[gpui::test]
fn delayed_removal_keeps_the_row_until_the_next_refresh(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.view.update(screen.cx, |view, cx| {
        view.toggle_setting(Toggle::DelayRemoval, cx);
    });
    screen.act("row-1-read");
    assert_eq!(screen.shown().len(), 9);
    assert!(screen.shows("row-1") && !screen.shows("row-1-read"));

    screen.keys("r");
    screen.wait(300);
    assert_eq!(screen.shown().len(), 8);
}

#[gpui::test]
fn read_notifications_can_be_fetched_too(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.act("row-1-check");
    assert_eq!(screen.shown().len(), 8);

    screen.view.update(screen.cx, |view, cx| {
        view.toggle_setting(Toggle::FetchRead, cx);
    });
    screen.wait(300);
    assert_eq!(screen.shown().len(), 9);
    assert!(!screen.shows("row-2-check") && screen.shows("row-2-read"));
}

#[gpui::test]
fn only_the_first_page_is_fetched_when_asked(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Many, cx);
    screen.view.update(screen.cx, |view, cx| {
        view.toggle_setting(Toggle::FetchAll, cx);
    });
    screen.wait(300);
    assert_eq!(screen.shown().len(), 50);
}

#[gpui::test]
fn grouping_by_date_drops_repository_headers(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Reference, cx);
    assert!(screen.shows("repository-0-gitify-app/notifications-test"));
    screen.keys("s");
    screen.scroll_to_and_click("choice-Date");
    screen.keys("h");
    assert!(!screen.shows("repository-0-gitify-app/notifications-test"));
    assert!(screen.shows("row-1"));
}

#[test]
fn a_missing_file_gives_the_defaults() {
    assert_eq!(SettingsFile::new(settings_path()).load(), Saved::default());
}

#[test]
fn a_broken_file_is_set_aside_and_not_lost() {
    let path = settings_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{ not json").unwrap();

    assert_eq!(SettingsFile::new(path.clone()).load(), Saved::default());
    let aside = fs::read_to_string(path.with_extension("broken.json")).unwrap();
    assert_eq!(aside, "{ not json");
}

#[test]
fn an_older_file_keeps_its_values_and_gains_new_ones() {
    let path = settings_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        r#"{ "settings": { "fetch_minutes": 900, "wrap_title": true } }"#,
    )
    .unwrap();

    let saved = SettingsFile::new(path).load();
    let expected = Settings {
        fetch_minutes: 60,
        wrap_title: true,
        ..Settings::default()
    };
    assert_eq!(saved.settings, expected);
    assert_eq!(saved.filters, Filters::default());
}
