//! What a look tells: a newer version shows one banner a start whose button opens the table's page, and anything else
//! shows nothing.

use std::time::Duration;

use kx_module_api::ports::{AppVersion, LinkError, NewsError};
use kx_module_api::{NoticeArg, NoticeAsk, args, keys};

use super::rig::{MINE, NEWER, NEWEST, Rig};
use crate::table::Table;

const WEEK: Duration = Duration::from_hours(7 * 24);

#[test]
fn a_newer_version_shows_one_banner_that_names_its_numbers_alone() {
    let news = Rig::new("on", NEWER).one();
    let want = (keys::NEWS_NEWER, Some(&NoticeAsk::OPEN_CLOSE));
    assert_eq!((news.key, news.ask), want);
    let other = |(name, _): &&(&str, NoticeArg)| *name != args::MODULE;
    let named: Vec<_> = news.args.iter().filter(other).collect();
    let numbers = NoticeArg::Text("1.3.0".to_owned());
    assert_eq!(named, [&(args::VERSION, numbers)]);
}

#[test]
fn each_version_is_told_once_a_start_and_an_older_page_after_it_never() {
    let mut rig = Rig::new("on", NEWER);
    assert_eq!(rig.told_keys(), [keys::NEWS_NEWER]);
    rig.pass(WEEK);
    rig.again(false);
    assert_eq!((rig.looks(), rig.told().len()), (2, 0), "told already");
    rig.fakes.news.set(Ok(NEWEST));
    rig.pass(WEEK);
    assert_eq!(rig.told_keys(), [keys::NEWS_NEWER], "a newer one still");
    rig.fakes.news.set(Ok(NEWER));
    rig.pass(WEEK);
    assert!(rig.told().is_empty(), "the page went back");
}

#[test]
fn the_next_start_tells_it_again_once_it_looks() {
    let mut rig = Rig::new("on", NEWER);
    rig.told();
    rig.fakes.calendar.advance(WEEK);
    rig.again(true);
    assert_eq!(rig.told_keys(), [keys::NEWS_NEWER]);
}

#[test]
fn the_button_opens_the_tables_page_and_close_opens_nothing() {
    let mut rig = Rig::new("on", NEWER);
    let news = rig.one();
    rig.answer(&news, false);
    assert_eq!(rig.fakes.web.opened(), []);
    rig.answer(&news, true);
    assert_eq!(rig.fakes.web.opened(), [Table::shipped().unwrap().page]);
    assert_eq!(rig.looks(), 1, "nothing is downloaded");
}

#[test]
fn a_page_that_does_not_open_is_told() {
    let mut rig = Rig::new("on", NEWER);
    let news = rig.one();
    rig.fakes.web.set_error(Some(LinkError::Unavailable));
    rig.answer(&news, true);
    assert_eq!(rig.told_keys(), [keys::NEWS_PAGE_FAILED]);
    rig.fakes.web.set_error(None);
    rig.no_threads();
    rig.answer(&news, true);
    assert_eq!(rig.told_keys(), [keys::NEWS_PAGE_FAILED], "no thread");
}

#[test]
fn an_equal_or_older_version_and_every_failure_show_nothing() {
    let older = AppVersion::new(1, 2, 2);
    let answers = [
        Ok(MINE),
        Ok(older),
        Err(NewsError::Host),
        Err(NewsError::Late),
        Err(NewsError::Net),
        Err(NewsError::Server),
        Err(NewsError::TooBig),
        Err(NewsError::BadFile),
        Err(NewsError::Internal),
        Err(NewsError::Gone),
    ];
    for answer in answers {
        let mut rig = Rig::new("on", MINE);
        rig.fakes.news.set(answer);
        rig.pass(WEEK);
        assert_eq!(rig.looks(), 2, "{answer:?}");
        assert!(rig.told().is_empty(), "{answer:?}");
    }
}
