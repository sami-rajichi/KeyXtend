//! A PC that sleeps each night (ADR-0111): the system's own wait stands still meanwhile, as Linux's and macOS's
//! monotonic time does, and each look still comes within a day after it is due.

use std::ops::RangeInclusive;
use std::time::Duration;

use kx_module_api::ports::NewsError;

use super::rig::{MINE, Rig};

const DAY: Duration = Duration::from_hours(24);
const WEEK: Duration = Duration::from_hours(7 * 24);
/// Days a PC is used for, and the hours of each it is awake.
const DAYS: u32 = 12 * 7;
const AWAKE_H: [u64; 2] = [8, 4];
/// Whether monotonic time counts the sleep, and where.
const SYSTEMS: [(bool, &str); 2] = [(true, "Windows"), (false, "Linux and macOS")];

/// A PC whose waits go on where its sleep stopped them.
struct Pc {
    rig: Rig,
    /// What is left of the actor's wait.
    left: Duration,
    /// Monotonic time counts the sleep.
    counts: bool,
    /// When each look began, in seconds since 1970.
    looks: Vec<i64>,
}

impl Pc {
    /// One that looked at its start; with `fails`, no look reads the page.
    fn new(counts: bool, fails: bool) -> Self {
        let mut rig = Rig::new("off", MINE);
        if fails {
            rig.fakes.news.set(Err(NewsError::Net));
        }
        rig.flip("on");
        let (left, looks) = (rig.actor.wait().unwrap(), vec![rig.now_s()]);
        Self {
            rig,
            left,
            counts,
            looks,
        }
    }

    /// Awake for `by`: each wait that ends in it ticks, as the thread does.
    fn work(&mut self, mut by: Duration) {
        while self.left <= by {
            by -= self.left;
            self.rig.pass(self.left);
            if self.rig.looks() > self.looks.len() {
                self.looks.push(self.rig.now_s());
            }
            self.left = self.rig.actor.wait().unwrap();
            assert!(!self.left.is_zero(), "it waits");
        }
        self.left -= by;
        self.rig.fakes.calendar.advance(by);
        self.rig.fakes.clock.advance(by);
    }

    /// Asleep for `by`: no wait goes on.
    fn sleep(&self, by: Duration) {
        self.rig.fakes.calendar.advance(by);
        if self.counts {
            self.rig.fakes.clock.advance(by);
        }
    }

    /// `DAYS` days of `awake` each, then the time between each two looks, the one since the last among them.
    fn gaps(mut self, awake: Duration) -> Vec<Duration> {
        for _ in 0..DAYS {
            self.work(awake);
            self.sleep(DAY.saturating_sub(awake));
        }
        self.looks.push(self.rig.now_s());
        let gap = |w: &[i64]| Duration::from_secs((w[1] - w[0]).unsigned_abs());
        self.looks.windows(2).map(gap).collect()
    }
}

/// Checks that each of `gaps` but the last, which no look ended, lies in `want`, and that none is longer.
fn assert_within(gaps: &[Duration], want: &RangeInclusive<Duration>, at: &str) {
    let (open, done) = gaps.split_last().unwrap();
    assert!(!done.is_empty(), "{at}: it looked again");
    assert!(done.iter().all(|g| want.contains(g)), "{at}: {done:?}");
    assert!(open <= want.end(), "{at}: {open:?} without a look");
}

#[test]
fn a_pc_that_sleeps_each_night_looks_within_a_day_after_each_week() {
    for (counts, system) in SYSTEMS {
        for hours in AWAKE_H {
            let gaps = Pc::new(counts, false).gaps(Duration::from_hours(hours));
            let at = format!("{system}, {hours} h a day");
            assert_within(&gaps, &(WEEK..=WEEK + DAY), &at);
        }
    }
}

/// The rest after a failed look is a day of monotonic time, which is a day awake where that stands still in sleep.
#[test]
fn a_failed_look_is_tried_again_after_a_day_or_after_a_day_awake() {
    for (counts, system) in SYSTEMS {
        for hours in AWAKE_H {
            let gaps = Pc::new(counts, true).gaps(Duration::from_hours(hours));
            let nights = if counts { 1 } else { 24 / hours };
            let most = DAY * (1 + u32::try_from(nights).unwrap());
            let at = format!("{system}, {hours} h a day");
            assert_within(&gaps, &(DAY..=most), &at);
        }
    }
}
