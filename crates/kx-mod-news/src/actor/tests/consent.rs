//! Nothing is asked of the network before a yes, and the question comes once a start until the user answers it.

use std::time::Duration;

use kx_module_api::{Notice, NoticeAsk, WriteError, keys};
use toml::Value;

use super::rig::{MINE, NEWER, Rig};
use crate::ID;
use crate::settings::{LOOK_KEY, LOOKED_AT_KEY};
use crate::table::Table;

const WEEK: Duration = Duration::from_hours(7 * 24);
/// Longer than any wait between two looks.
const YEAR: Duration = Duration::from_hours(365 * 24);

#[test]
fn a_first_start_asks_once_and_looks_at_nothing_however_long_it_waits() {
    let mut rig = Rig::new("ask", NEWER);
    let question = rig.one();
    let want = (keys::NEWS_ASK, Some(&NoticeAsk::YES_NO_SKIP));
    assert_eq!((question.key, question.ask), want);
    assert_eq!(rig.actor.wait(), None, "it waits for an answer alone");
    rig.pass(YEAR);
    assert_eq!((rig.looks(), rig.told_keys().len()), (0, 0));
    assert_eq!(rig.saved(LOOK_KEY), Value::from("ask"));
}

#[test]
fn a_yes_is_saved_and_looks_at_once_at_the_tables_address() {
    let mut rig = Rig::new("ask", MINE);
    rig.answer(&rig.one(), true);
    assert_eq!(rig.saved(LOOK_KEY), Value::from("on"));
    let asked = rig.fakes.news.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].address, Table::shipped().unwrap().address);
    assert_eq!(rig.saved(LOOKED_AT_KEY), Value::from(rig.now_s()));
    assert!(rig.told().is_empty(), "this copy is the newest");
}

#[test]
fn a_no_is_saved_and_nothing_is_ever_read_or_asked_again() {
    let mut rig = Rig::new("ask", NEWER);
    rig.answer(&rig.one(), false);
    assert_eq!(rig.saved(LOOK_KEY), Value::from("off"));
    rig.pass(YEAR);
    rig.again(true);
    rig.pass(YEAR);
    assert_eq!((rig.looks(), rig.told_keys().len()), (0, 0));
}

#[test]
fn a_question_closed_unanswered_comes_back_at_the_next_start_and_not_before() {
    let mut rig = Rig::new("ask", NEWER);
    assert_eq!(rig.told_keys(), [keys::NEWS_ASK]);
    rig.again(false);
    rig.pass(YEAR);
    assert!(rig.told().is_empty(), "the module's restart asks nothing");
    rig.again(true);
    assert_eq!(rig.told_keys(), [keys::NEWS_ASK]);
    assert_eq!(rig.looks(), 0);
}

#[test]
fn a_no_after_a_yes_stops_the_looks() {
    let mut rig = Rig::new("ask", MINE);
    let question = rig.one();
    rig.answer(&question, true);
    rig.answer(&question, false);
    rig.pass(YEAR);
    assert_eq!(rig.looks(), 1);
    assert_eq!(rig.saved(LOOK_KEY), Value::from("off"));
}

#[test]
fn a_yes_that_cannot_be_saved_still_holds_for_this_run() {
    let mut rig = Rig::new("ask", MINE);
    rig.host.sink.refuse(Some(WriteError::Unsaved));
    rig.answer(&rig.one(), true);
    assert_eq!(rig.looks(), 1);
    rig.pass(WEEK);
    assert_eq!(rig.looks(), 2);
}

#[test]
fn an_answer_to_another_notice_of_the_module_changes_nothing() {
    let mut rig = Rig::new("off", NEWER);
    rig.answer(&Notice::about(keys::NEWS_NEWEST, ID), true);
    assert_eq!((rig.looks(), rig.fakes.web.opened().len()), (0, 0));
    assert_eq!(rig.saved(LOOK_KEY), Value::from("off"));
}
