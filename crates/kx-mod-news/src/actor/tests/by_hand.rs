//! The Look now button: it looks whatever the switch says, answers in words each time, also when Settings restarts the
//! module meanwhile, and joins a look under way.

use std::time::Duration;

use kx_module_api::keys;
use kx_module_api::ports::NewsError;
use toml::Value;

use super::super::Msg;
use super::rig::{MINE, NEWER, Rig};
use crate::settings::LOOK_KEY;

const DAY: Duration = Duration::from_hours(24);
const WEEK: Duration = Duration::from_hours(7 * 24);
/// The longest a look lasts on the default settings.
const LONGEST: Duration = Duration::from_secs(45);

#[test]
fn it_says_newest_newer_or_unreached_each_time_it_is_pressed() {
    let cases = [
        (Ok(MINE), keys::NEWS_NEWEST),
        (Ok(NEWER), keys::NEWS_NEWER),
        (Ok(NEWER), keys::NEWS_NEWER),
        (Err(NewsError::Net), keys::NEWS_UNREACHED),
        (Err(NewsError::BadFile), keys::NEWS_UNREACHED),
    ];
    for look in ["ask", "on", "off"] {
        let mut rig = Rig::new(look, MINE);
        rig.told();
        for (answer, key) in cases {
            rig.fakes.news.set(answer);
            rig.send(Msg::LookNow);
            assert_eq!(rig.told_keys(), [key], "{look}");
        }
        let saved = rig.saved(LOOK_KEY);
        assert_eq!(saved, Value::from(look), "a press answers no question");
    }
}

#[test]
fn it_starts_no_weekly_look_by_itself() {
    let mut rig = Rig::new("off", MINE);
    rig.send(Msg::LookNow);
    assert_eq!((rig.looks(), rig.actor.wait()), (1, None));
    rig.pass(52 * WEEK);
    assert_eq!(rig.looks(), 1);
}

#[test]
fn a_press_during_a_look_joins_it_and_is_answered_once() {
    let mut rig = Rig::new("on", MINE);
    rig.hold();
    rig.pass(WEEK);
    assert_eq!(rig.actor.wait(), None, "the look is under way");
    rig.send(Msg::LookNow);
    rig.send(Msg::LookNow);
    assert_eq!(rig.told(), []);
    rig.release();
    assert_eq!(rig.looks(), 2, "one look for the week and both presses");
    assert_eq!(rig.told_keys(), [keys::NEWS_NEWEST]);
}

/// Each change of `[news]` starts the module again, which leaves the running look behind (ADR-0111).
#[test]
fn a_press_is_answered_once_though_settings_restarts_the_module_meanwhile() {
    let cases = [
        (Ok(MINE), keys::NEWS_NEWEST),
        (Ok(NEWER), keys::NEWS_NEWER),
        (Err(NewsError::Net), keys::NEWS_UNREACHED),
    ];
    for (from, to) in [("on", "off"), ("off", "on"), ("ask", "on")] {
        for (answer, key) in cases {
            let mut rig = Rig::new(from, MINE);
            rig.told();
            rig.fakes.news.set(answer);
            rig.hold();
            rig.send(Msg::LookNow);
            rig.flip(to);
            rig.flip(from);
            rig.flip(to);
            assert_eq!(rig.told(), [], "still looking");
            rig.release();
            assert_eq!(rig.told_keys(), [key], "{from} to {to}");
            rig.flip(from);
            rig.release();
            assert_eq!(rig.told(), [], "{from} to {to}: answered once");
        }
    }
}

#[test]
fn settings_hears_that_a_look_asked_for_runs_until_its_answer() {
    let mut rig = Rig::new("on", MINE);
    rig.hold();
    rig.pass(WEEK);
    assert_eq!(rig.running(), [], "nobody asked for the week's look");
    rig.send(Msg::LookNow);
    assert_eq!(rig.running(), [true]);
    rig.release();
    assert_eq!(rig.running(), [false]);
    rig.send(Msg::LookNow);
    rig.flip("off");
    assert_eq!(rig.running(), [true, true], "the new start looks again");
    rig.release();
    assert_eq!(rig.running(), [false]);
    rig.no_threads();
    rig.send(Msg::LookNow);
    assert_eq!(rig.running(), [true, false], "it could not start");
}

#[test]
fn a_press_that_joined_the_weeks_look_is_answered_over_a_restart_too() {
    let mut rig = Rig::new("on", MINE);
    rig.hold();
    rig.pass(WEEK);
    rig.send(Msg::LookNow);
    rig.flip("off");
    rig.release();
    assert_eq!(rig.told_keys(), [keys::NEWS_NEWEST]);
}

/// The feature was switched off and, much later, on again: that is no restart, and the press is long past.
#[test]
fn a_press_cut_off_longer_ago_than_a_look_lasts_is_dropped() {
    let mut rig = Rig::new("off", MINE);
    rig.hold();
    rig.send(Msg::LookNow);
    rig.pass(LONGEST + Duration::from_secs(1));
    rig.flip("on");
    rig.pass(DAY);
    rig.release();
    assert_eq!(rig.looks(), 2, "the dropped look, then the week's");
    assert_eq!(rig.told(), [], "nobody waits for the week's words");
}

#[test]
fn a_press_that_fails_plans_no_sooner_weekly_look() {
    let mut rig = Rig::new("on", MINE);
    rig.pass(DAY);
    rig.fakes.news.set(Err(NewsError::Net));
    rig.send(Msg::LookNow);
    assert_eq!(rig.told_keys(), [keys::NEWS_UNREACHED]);
    rig.pass(DAY);
    assert_eq!(rig.looks(), 2, "the week is not over");
}

#[test]
fn a_no_during_a_look_drops_what_it_finds() {
    let mut rig = Rig::new("ask", NEWER);
    let question = rig.one();
    rig.hold();
    rig.answer(&question, true);
    rig.answer(&question, false);
    rig.release();
    assert_eq!(rig.told(), []);
    assert_eq!(rig.actor.wait(), None);
}
