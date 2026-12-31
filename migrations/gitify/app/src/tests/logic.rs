use crate::search::{Qualifier, SearchToken, suggestions};
use crate::time::{DAY, date, relative};
use crate::views::pills::visible_count;
use crate::views::row::split_code;

#[test]
fn search_words_are_read_the_way_gitify_reads_them() {
    let token = SearchToken::parse("  Title: deploy failed ").unwrap();
    assert_eq!(token.qualifier, Qualifier::Title);
    assert_eq!(token.text(), "title:deploy");

    assert_eq!(
        SearchToken::parse("repo:Owner/Name").unwrap().value,
        "Owner/Name"
    );
    assert!(SearchToken::parse("title:").is_none());
    assert!(SearchToken::parse("deploy").is_none());
    assert!(SearchToken::parse("").is_none());
}

#[test]
fn suggestions_follow_what_is_typed() {
    assert_eq!(suggestions("", true).len(), 5);
    assert_eq!(suggestions("", false).len(), 3);
    assert_eq!(suggestions("re", true), [Qualifier::Repo]);
    assert!(suggestions("xyz", true).is_empty());
}

#[test]
fn times_read_naturally() {
    let now = 1_800_000_000;
    assert_eq!(relative(now - 5, now), "now");
    assert_eq!(relative(now - 60, now), "1 minute ago");
    assert_eq!(relative(now - 59 * 60, now), "59 minutes ago");
    assert_eq!(relative(now - 3 * 3600, now), "3 hours ago");
    assert_eq!(relative(now - DAY, now), "yesterday");
    assert_eq!(relative(now - 4 * DAY, now), "4 days ago");
    assert_eq!(relative(1_495_302_717, now), "on May 20, 2017");
    assert_eq!(relative(now + 500, now), "now");
}

#[test]
fn dates_handle_leap_years() {
    assert_eq!(date(0), "Jan 1, 1970");
    assert_eq!(date(951_782_400), "Feb 29, 2000");
    assert_eq!(date(1_798_675_200), "Dec 31, 2026");
}

#[test]
fn code_in_titles_loses_its_backticks() {
    let (text, code) = split_code("Move `useNotifications` out");
    assert_eq!(text, "Move useNotifications out");
    assert_eq!(&text[code[0].clone()], "useNotifications");

    assert_eq!(split_code("One ` alone").0, "One ` alone");
    assert_eq!(split_code("Empty `` pair").0, "Empty `` pair");
    assert_eq!(split_code("naïve `é` ok").0, "naïve é ok");
}

#[test]
fn pills_that_do_not_fit_make_room_for_the_more_chip() {
    let widths = [30., 30., 30.];
    assert_eq!(visible_count(&widths, 98., 30.), 3);
    assert_eq!(visible_count(&widths, 97., 30.), 1);
    assert_eq!(visible_count(&widths, 20., 30.), 0);
    assert_eq!(visible_count(&[], 20., 30.), 0);
}
