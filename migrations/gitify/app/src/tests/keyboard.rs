use gpui::TestAppContext;

use super::screen::Screen;
use crate::sample::Scenario;
use crate::shortcuts::Page;

#[gpui::test]
fn every_shortcut_does_its_job(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);

    screen.keys("n");
    assert_eq!(screen.opened(), "https://github.com/notifications");
    screen.keys("i");
    assert_eq!(screen.opened(), "https://github.com/issues");
    screen.keys("p");
    assert_eq!(screen.opened(), "https://github.com/pulls");

    screen.keys("f");
    assert_eq!(screen.read(|view| view.page), Page::Filters);
    screen.keys("f");
    assert_eq!(screen.read(|view| view.page), Page::Inbox);
    screen.keys("s");
    assert_eq!(screen.read(|view| view.page), Page::Settings);
    screen.keys("h");
    assert_eq!(screen.read(|view| view.page), Page::Inbox);
    screen.wait(300);

    screen.keys("r");
    assert!(screen.read(|view| view.is_fetching));
    screen.wait(300);
    assert!(!screen.read(|view| view.is_fetching));

    screen.keys("w");
    screen.wait(300);
    assert_eq!(screen.shown(), ["2", "3", "4", "5", "7", "9"]);
    screen.keys("w");
    screen.wait(300);
    assert_eq!(screen.shown().len(), 9);
}

#[gpui::test]
fn sidebar_buttons_match_their_shortcuts(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.click("sidebar-notifications");
    assert_eq!(screen.opened(), "https://github.com/notifications");
    screen.click("sidebar-issues");
    assert_eq!(screen.opened(), "https://github.com/issues");
    screen.click("sidebar-pull-requests");
    assert_eq!(screen.opened(), "https://github.com/pulls");
    screen.click("sidebar-settings");
    assert_eq!(screen.read(|view| view.page), Page::Settings);
    screen.click("sidebar-filters");
    assert_eq!(screen.read(|view| view.page), Page::Filters);
    screen.click("sidebar-home");
    assert_eq!(screen.read(|view| view.page), Page::Inbox);
    screen.wait(300);
    screen.click("sidebar-refresh");
    assert!(screen.read(|view| view.is_fetching));
    screen.wait(300);
    screen.click("sidebar-focused-mode");
    screen.wait(300);
    assert_eq!(screen.shown().len(), 6);
}

#[gpui::test]
fn shortcuts_with_ctrl_are_left_alone(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("ctrl-f");
    assert_eq!(screen.read(|view| view.page), Page::Inbox);
}

#[gpui::test]
fn the_list_works_without_a_mouse(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Reference, cx);
    let sidebar_buttons = 8;
    let header_buttons = 4;
    for _ in 0..sidebar_buttons + header_buttons + 1 {
        screen.keys("tab");
    }
    screen.press_enter();
    assert!(screen.opened().contains("/issues/123"));
    screen.wait(200);
    assert_eq!(screen.shown(), ["2"]);

    screen.keys("f");
    assert_eq!(screen.read(|view| view.page), Page::Filters);
}

#[gpui::test]
fn escape_closes_an_open_help_box(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("s");
    screen.click("help-Theme");
    assert!(screen.shows("help-Theme-text"));
    screen.keys("escape");
    assert!(!screen.shows("help-Theme-text"));
    assert_eq!(screen.read(|view| view.page), Page::Settings);
}

#[gpui::test]
fn pages_show_their_scrollbar_as_soon_as_they_open(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    assert!(screen.shows("scrollbar"));
    screen.keys("s");
    assert!(screen.shows("scrollbar"));
    screen.keys("f");
    assert!(screen.shows("scrollbar"));
}
