//! When a look is due: once `every_days` are over by monotonic time or by the date, as either clock may stop or jump,
//! and never sooner than `retry_h` after the last try of this run. Both clocks are read again every `check_s`.

use std::time::Duration;

use kx_module_api::{MS_PER_S, Mono};

use super::Actor;
use crate::plan::first_wait;

impl Actor {
    /// Looks once a look is due.
    pub(crate) fn tick(&mut self) {
        if self.due() {
            self.look();
        }
    }

    /// How long the loop waits for a message before it ticks again; no limit without a yes or while a look runs. A wait
    /// is never longer than `check_s`, as the system's own stands still while the PC sleeps.
    pub(crate) fn wait(&self) -> Option<Duration> {
        let left = self.planned()?.saturating_since(self.now());
        Some(left.max(self.rest()).min(self.settings.check_every()))
    }

    /// True when the next look may start now.
    fn due(&self) -> bool {
        let over = |next| self.now() >= next || self.left().is_zero();
        self.planned().is_some_and(over) && self.rest().is_zero()
    }

    /// When `every_days` are over by monotonic time; none without a yes or while a look runs.
    fn planned(&self) -> Option<Mono> {
        self.next.filter(|_| !self.looking)
    }

    /// What the date leaves of `every_days` since the last look that read the page.
    pub(super) fn left(&self) -> Duration {
        first_wait(self.now_s(), self.settings.looked_at, self.settings.every())
    }

    /// What is left of `retry_h` since the last try.
    fn rest(&self) -> Duration {
        let passed = |at| self.now().saturating_since(at);
        let tried = self.said().tried;
        tried.map_or(Duration::ZERO, |at| {
            self.settings.retry().saturating_sub(passed(at))
        })
    }

    /// Monotonic time.
    pub(super) fn now(&self) -> Mono {
        self.ports.clock.now()
    }

    /// The wall clock, in seconds since 1970.
    pub(super) fn now_s(&self) -> i64 {
        self.ports.calendar.now().unix_ms / i64::from(MS_PER_S)
    }
}
