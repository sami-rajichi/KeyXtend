//! One look a week by the injected clock or calendar, a failed one tried again the next day or at the next start, and
//! clocks that stop or jump, which put no look off for good and cost one a day at most.

use std::time::Duration;

use kx_module_api::ports::{Date, NewsError};
use toml::Value;

use super::super::Msg;
use super::rig::{MINE, Rig};
use crate::settings::LOOKED_AT_KEY;

const MINUTE: Duration = Duration::from_mins(1);
const HOUR: Duration = Duration::from_hours(1);
const DAY: Duration = Duration::from_hours(24);
const WEEK: Duration = Duration::from_hours(7 * 24);
/// A minute short of a day, and of a week.
const ALMOST: Duration = Duration::from_mins(24 * 60 - 1);
const NEARLY: Duration = Duration::from_mins(7 * 24 * 60 - 1);

/// Sets the wall clock of `rig` to noon on New Year's Day of `year`.
fn set_year(rig: &Rig, year: u16) {
    let date = Date::new(year, 1, 1).unwrap();
    rig.fakes.calendar.set(date, 12, 0);
}

#[test]
fn a_look_comes_once_a_week() {
    let mut rig = Rig::new("on", MINE);
    assert_eq!(rig.looks(), 1, "never looked, so the start looks");
    rig.pass(NEARLY);
    assert_eq!((rig.looks(), rig.actor.wait()), (1, Some(MINUTE)));
    rig.pass(MINUTE);
    assert_eq!(rig.looks(), 2);
}

/// The system's own wait may stop while the PC sleeps and has a longest time, so none is longer than `check_s`, the
/// rest after a failed look included.
#[test]
fn no_single_wait_is_longer_than_the_time_to_a_check() {
    let mut rig = Rig::new("on", MINE);
    assert_eq!(rig.actor.wait(), Some(HOUR), "right after a look");
    rig.pass(2 * DAY);
    assert_eq!((rig.looks(), rig.actor.wait()), (1, Some(HOUR)));
    rig.fakes.news.set(Err(NewsError::Net));
    rig.pass(5 * DAY);
    assert_eq!((rig.looks(), rig.actor.wait()), (2, Some(HOUR)), "failed");
    for (key, value) in [("every_days", 90), ("check_s", 60)] {
        rig.host.put(key, Value::from(value));
    }
    rig.again(false);
    for _ in 0..30 {
        assert_eq!((rig.looks(), rig.actor.wait()), (2, Some(MINUTE)));
        rig.pass(DAY);
    }
}

#[test]
fn a_start_within_the_week_waits_for_the_rest_of_it() {
    let mut rig = Rig::new("on", MINE);
    rig.pass(2 * DAY);
    rig.again(true);
    assert_eq!(rig.looks(), 1);
    rig.pass(4 * DAY + ALMOST);
    assert_eq!((rig.looks(), rig.actor.wait()), (1, Some(MINUTE)));
    rig.pass(MINUTE);
    assert_eq!(rig.looks(), 2);
}

/// The wait goes on where the sleep stopped it, and Linux's and macOS's monotonic time stands still meanwhile.
#[test]
fn a_pc_that_slept_a_week_looks_within_an_hour_of_waking() {
    for (counts, system) in [(true, "Windows"), (false, "Linux and macOS")] {
        let mut rig = Rig::new("on", MINE);
        rig.pass(DAY);
        let left = rig.actor.wait().unwrap();
        rig.fakes.calendar.advance(WEEK);
        if counts {
            rig.fakes.clock.advance(WEEK);
        }
        rig.pass(left);
        assert_eq!((left, rig.looks()), (HOUR, 2), "{system}");
        rig.pass(NEARLY);
        assert_eq!(rig.looks(), 2, "{system}: then a week again");
    }
}

#[test]
fn offline_for_months_stays_quiet_and_tries_once_a_day_and_at_each_start() {
    let mut rig = Rig::new("on", MINE);
    rig.fakes.news.set(Err(NewsError::Net));
    rig.pass(WEEK);
    let before = rig.looks();
    for day in 1..=90 {
        rig.pass(ALMOST);
        assert_eq!(rig.looks(), before + day - 1);
        rig.pass(MINUTE);
        assert_eq!(rig.looks(), before + day);
    }
    let saved = rig.saved(LOOKED_AT_KEY);
    rig.again(true);
    assert_eq!(rig.looks(), before + 91, "the next start tries too");
    assert_eq!(rig.saved(LOOKED_AT_KEY), saved, "no page was read");
    assert!(rig.told().is_empty(), "never a word");
}

#[test]
fn a_restart_of_the_module_tries_no_sooner_than_a_day_after_the_last_try() {
    let mut rig = Rig::new("off", MINE);
    rig.fakes.news.set(Err(NewsError::Net));
    rig.flip("on");
    assert_eq!(rig.looks(), 1, "switched on, it looks at once");
    rig.pass(HOUR);
    rig.flip("off");
    rig.flip("on");
    rig.pass(Duration::from_mins(23 * 60 - 1));
    assert_eq!((rig.looks(), rig.actor.wait()), (1, Some(MINUTE)));
    rig.pass(MINUTE);
    assert_eq!(rig.looks(), 2);
}

#[test]
fn a_clock_that_jumps_ahead_and_back_costs_one_look_a_day_at_most() {
    let mut rig = Rig::new("on", MINE);
    for (done, year) in (1..).zip([2999, 2026, 1990, 2400, 2027]) {
        set_year(&rig, year);
        rig.pass(ALMOST);
        assert_eq!(rig.looks(), done, "{year}: not twice that day");
        rig.pass(MINUTE);
        assert_eq!(rig.looks(), done + 1, "{year}: the next day looks");
        assert_eq!(rig.saved(LOOKED_AT_KEY), Value::from(rig.now_s()));
    }
    let before = rig.looks();
    rig.pass(NEARLY);
    assert_eq!(rig.looks(), before, "the clock is right again");
    rig.pass(MINUTE);
    assert_eq!(rig.looks(), before + 1);
}

#[test]
fn a_clock_set_far_ahead_or_back_never_stops_the_look_at_a_start() {
    let mut rig = Rig::new("on", MINE);
    for (year, why) in [(2999, "ahead"), (2026, "back"), (1990, "long ago")] {
        set_year(&rig, year);
        let before = rig.looks();
        rig.again(true);
        assert_eq!(rig.looks(), before + 1, "{why}");
    }
}

/// A clock that stands still, or goes back within the week, hides the week from the date; monotonic time still counts.
#[test]
fn a_clock_that_loses_days_puts_the_look_off_no_longer_than_a_week() {
    let mut rig = Rig::new("on", MINE);
    rig.fakes.clock.advance(WEEK);
    rig.pass(Duration::ZERO);
    assert_eq!(rig.looks(), 2);
}

#[test]
fn a_wall_clock_before_1970_saves_no_time_the_settings_refuse() {
    let mut rig = Rig::new("off", MINE);
    rig.fakes
        .calendar
        .set(Date::new(1960, 1, 1).unwrap(), 12, 0);
    rig.send(Msg::LookNow);
    assert_eq!(rig.looks(), 1);
    assert_eq!(rig.saved(LOOKED_AT_KEY), Value::from(0));
}

#[test]
fn a_look_whose_thread_cannot_start_counts_as_one_that_failed() {
    let mut rig = Rig::new("on", MINE);
    rig.no_threads();
    rig.pass(WEEK);
    assert_eq!((rig.looks(), rig.actor.wait()), (1, Some(HOUR)));
    assert_eq!(rig.told(), []);
}
