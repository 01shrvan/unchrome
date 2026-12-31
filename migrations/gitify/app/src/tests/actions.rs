use gpui::{MouseButton, TestAppContext};

use super::screen::{Screen, settings_path};
use crate::host::Action;
use crate::inbox::Item;
use crate::main_view::{COPIED_TIME, EXIT_TIME, Status};
use crate::sample::Scenario;

#[gpui::test]
fn loads_every_notification(cx: &mut TestAppContext) {
    let mut screen = Screen::open_loading(Scenario::Sample, settings_path(), cx);
    assert_eq!(screen.read(|view| view.status), Status::Loading);

    screen.wait(300);
    assert_eq!(screen.read(|view| view.status), Status::Ready);
    assert_eq!(screen.shown().len(), 9);
    assert!(screen.shows("row-1") && screen.shows("row-2"));
    assert!(screen.shows("account-0"));
}

#[gpui::test]
fn opening_a_row_opens_the_page_and_marks_it_as_read(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.act("row-1-open");

    assert_eq!(
        screen.opened(),
        "https://github.com/gitify-app/notifications-test/issues/123?notification_referrer_id=MDE4Ok5vdGlmaWNhdGlvblRocmVhZDE6MQ%3D%3D"
    );
    assert!(!screen.shown().contains(&"1".to_string()));
    assert!(!screen.read(|view| view.host.is_done("1")));
}

#[gpui::test]
fn opening_marks_as_done_when_that_setting_is_on(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen
        .view
        .update(screen.cx, |view, _| view.settings.done_on_open = true);
    screen.act("row-1-open");
    assert!(screen.read(|view| view.host.is_done("1")));
}

#[gpui::test]
fn each_row_button_does_its_job(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);

    screen.act("row-1-read");
    assert!(!screen.shown().contains(&"1".to_string()));
    assert!(!screen.read(|view| view.host.is_done("1")));
    assert!(screen.read(|view| view.host.is_subscribed("1")));

    screen.act("row-2-check");
    assert!(!screen.shown().contains(&"2".to_string()));
    assert!(screen.read(|view| view.host.is_done("2")));

    screen.act("row-3-bell-slash");
    assert!(!screen.shown().contains(&"3".to_string()));
    assert!(!screen.read(|view| view.host.is_subscribed("3")));
    assert!(!screen.read(|view| view.host.is_done("3")));
    assert_eq!(screen.opened(), "");

    screen.keys("r");
    screen.wait(300);
    assert_eq!(screen.shown(), ["4", "5", "6", "7", "8", "9"]);
}

#[gpui::test]
fn unsubscribing_marks_as_done_when_that_setting_is_on(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.view.update(screen.cx, |view, _| {
        view.settings.done_on_unsubscribe = true
    });
    screen.act("row-1-bell-slash");
    assert!(screen.read(|view| view.host.is_done("1")));
}

#[gpui::test]
fn a_row_stays_until_its_exit_animation_ends(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.click("row-1-check");
    assert!(screen.read(|view| view.inbox.leaving.contains("1")));
    assert!(!screen.shows("row-1-check"));

    screen.wait(EXIT_TIME);
    assert!(!screen.shows("row-1"));
}

#[gpui::test]
fn a_refused_action_brings_the_row_back(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Failing, cx);
    for (button, action) in [
        ("row-1-read", Action::Read),
        ("row-1-check", Action::Done),
        ("row-1-bell-slash", Action::Unsubscribe),
    ] {
        screen.act(button);
        assert_eq!(screen.shown().len(), 9);
        assert!(screen.shows("row-1"));
        assert_eq!(
            screen.read(|view| view.inbox.failed.get("1").copied()),
            Some(action)
        );
    }
}

#[gpui::test]
fn repository_buttons_act_on_the_whole_repository(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.act("repository-0-gitify-app/notifications-test-done");
    assert_eq!(screen.shown(), ["7", "8", "9"]);
    assert!(screen.read(|view| view.host.is_done("6")));

    screen.act("repository-1-myorg/notifications-test-read");
    assert!(screen.shown().is_empty());
    assert!(!screen.read(|view| view.host.is_done("7")));
}

#[gpui::test]
fn headers_open_pages_and_fold(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);

    screen.click("account-0-profile");
    assert_eq!(screen.opened(), "https://github.com/octocat");
    screen.click("account-0-issues");
    assert_eq!(screen.opened(), "https://github.com/issues");
    screen.click("account-0-pulls");
    assert_eq!(screen.opened(), "https://github.com/pulls");
    screen.click("repository-0-gitify-app/notifications-test-open");
    assert_eq!(
        screen.opened(),
        "https://github.com/gitify-app/notifications-test"
    );
    assert!(screen.shows("row-1"));

    screen.click("repository-0-gitify-app/notifications-test-toggle");
    assert!(!screen.shows("row-1") && screen.shows("row-7"));
    screen.click_empty_part("repository-0-gitify-app/notifications-test");
    assert!(screen.shows("row-1"));

    screen.click("account-0-toggle");
    assert!(!screen.shows("repository-0-gitify-app/notifications-test"));
    screen.click_empty_part("account-0");
    assert!(screen.shows("repository-0-gitify-app/notifications-test"));
}

#[gpui::test]
fn right_click_copies_the_link(cx: &mut TestAppContext) {
    let link = "https://github.com/gitify-app/notifications-test/issues/123";
    let mut screen = Screen::open(Scenario::Sample, cx);

    screen.press("row-1", MouseButton::Right);
    let copied = screen.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(link));
    assert!(screen.shows("link-copied"));
    assert_eq!(screen.shown().len(), 9);

    screen.wait(COPIED_TIME);
    assert!(!screen.shows("link-copied"));
}

#[gpui::test]
fn ctrl_c_copies_the_link_of_the_focused_row(cx: &mut TestAppContext) {
    let link = "https://github.com/gitify-app/notifications-test/issues/123";
    let mut screen = Screen::open(Scenario::Sample, cx);

    for _ in 0..30 {
        screen.keys("tab ctrl-c");
        if screen.shows("link-copied") {
            break;
        }
    }
    let copied = screen.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(link));
    assert_eq!(screen.shown().len(), 9);
}

#[gpui::test]
fn empty_and_offline_screens_replace_the_list(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Empty, cx);
    assert!(screen.read(|view| view.is_everything_read()));
    assert!(!screen.shows("repository-0-gitify-app/notifications-test"));
}

#[gpui::test]
fn losing_the_network_shows_the_offline_screen(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Offline, cx);
    assert_eq!(screen.read(|view| view.status), Status::Offline);
    screen.keys("r");
    screen.wait(300);
    assert_eq!(screen.read(|view| view.status), Status::Offline);
}

#[gpui::test]
fn a_long_list_only_draws_what_is_near_the_window(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Many, cx);
    assert_eq!(screen.shown().len(), 500);
    assert!(screen.shows("row-many-0"));
    assert!(!screen.shows("row-many-100"));

    screen.keys("end");
    assert!(screen.shows("row-many-499"));
    assert!(!screen.shows("row-many-0"));
    screen.keys("home");
    assert!(screen.shows("row-many-0"));
}

#[gpui::test]
fn the_repository_header_sticks_while_scrolling(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Many, cx);
    assert!(!screen.shows("sticky-0-octo-org/project-01"));

    screen.keys("pagedown");
    assert!(screen.shows("sticky-0-octo-org/project-01"));
    screen.act("sticky-0-octo-org/project-01-done");
    assert_eq!(screen.shown().len(), 480);
    assert!(matches!(
        screen.read(|view| view.items[0].clone()),
        Item::Repository { name, .. } if name == "octo-org/project-02"
    ));
}

#[gpui::test]
fn the_scrollbar_knows_the_length_of_a_long_list(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Many, cx);
    let length = screen.read(|view| f32::from(view.list.max_offset_for_scrollbar().y));
    assert!((20_000. ..30_000.).contains(&length), "{length}");

    screen.drag("scrollbar", 188.);
    let first = screen.read(|view| view.list.logical_scroll_top().item_ix);
    assert!((220..300).contains(&first), "{first}");
}

#[gpui::test]
fn hovering_explains_buttons_and_hidden_pills(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.hover("sidebar-refresh");
    assert!(!screen.shows("hint"));
    screen.wait(500);
    assert!(screen.shows("hint"));

    screen.hover("row-3-pill-kebab-horizontal");
    screen.wait(500);
    assert!(!screen.shows("hint"));
    assert!(screen.shows("hidden-pills"));
}
