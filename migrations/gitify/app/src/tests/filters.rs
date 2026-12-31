use gpui::TestAppContext;

use super::screen::Screen;
use crate::sample::Scenario;

#[gpui::test]
fn choices_narrow_the_list_and_can_be_cleared(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.click("sidebar-filters");
    screen.click("User(Known(Bot))");
    assert_eq!(screen.shown(), ["1"]);
    screen.click("User(Known(User))");
    assert_eq!(screen.shown(), ["1", "3", "5", "7", "9"]);

    screen.click("go-back");
    assert!(screen.shows("row-1") && !screen.shows("row-2"));

    screen.keys("f");
    screen.click("clear-filters");
    assert_eq!(screen.shown().len(), 9);
}

#[gpui::test]
fn every_group_of_choices_filters(cx: &mut TestAppContext) {
    use crate::filters::{Choice, StateGroup};
    use crate::model::{Reason, SubjectType};

    let mut screen = Screen::open(Scenario::Sample, cx);
    for (choice, expected) in [
        (Choice::Subject(SubjectType::PullRequest), vec!["3", "7"]),
        (Choice::State(StateGroup::Merged), vec!["7"]),
        (Choice::State(StateGroup::Other), vec!["4", "5", "6", "8"]),
        (Choice::Reason(Reason::Author), vec!["2", "5"]),
    ] {
        screen
            .view
            .update(screen.cx, |view, cx| view.toggle_filter(choice, cx));
        assert_eq!(screen.shown(), expected, "{choice:?}");
        screen
            .view
            .update(screen.cx, |view, cx| view.toggle_filter(choice, cx));
    }
}

#[gpui::test]
fn typed_words_become_search_filters(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("f");
    screen.click("include-box");
    assert!(screen.shows("search-suggestions"));

    screen.cx.simulate_input("title:release");
    screen.keys("enter");
    assert_eq!(screen.shown(), ["8"]);
    assert!(screen.shows("include-remove-title:release"));

    screen.cx.simulate_input("title:bump");
    screen.keys("space");
    assert_eq!(screen.shown(), ["7", "8"]);

    screen.click("exclude-box");
    screen.cx.simulate_input("author:OCTOCAT");
    screen.keys("enter");
    assert_eq!(screen.shown(), ["8"]);

    screen.keys("backspace");
    assert_eq!(screen.shown(), ["7", "8"]);
    screen.click("include-remove-title:release");
    assert_eq!(screen.shown(), ["7"]);
}

#[gpui::test]
fn leaving_the_search_box_keeps_what_was_typed(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("f");
    screen.click("include-box");
    screen.cx.simulate_input("org:myorg");
    screen.click("exclude-box");
    assert_eq!(screen.shown(), ["7", "8", "9"]);
}

#[gpui::test]
fn shortcuts_do_not_fire_while_typing(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("f");
    screen.click("include-box");
    screen.keys("s f r i");
    assert!(screen.shows("include-box"));
    assert_eq!(screen.opened(), "");
}

#[gpui::test]
fn choices_that_need_details_are_ignored_without_them(cx: &mut TestAppContext) {
    let mut screen = Screen::open(Scenario::Sample, cx);
    screen.keys("f");
    screen.click("User(Known(Bot))");
    screen.view.update(screen.cx, |view, cx| {
        view.toggle_setting(crate::settings::Toggle::Detailed, cx);
    });
    screen.wait(300);
    assert_eq!(screen.shown().len(), 9);

    screen.click("User(Known(User))");
    assert_eq!(screen.read(|view| view.filters.users.len()), 1);
}
