//! What the date leaves of the wait for the next look. A date that makes no sense leaves nothing, so a clock that
//! jumped never puts a look off for good.

use std::time::Duration;

/// Seconds since 1970 for a look that never was.
pub(crate) const NEVER: i64 = 0;

/// How long a look still waits at `now` when the last was at `last` (both in seconds since 1970) and one comes `every`
/// so often: never longer than `every`, and not at all after a clock that went back.
#[must_use]
pub(crate) fn first_wait(now: i64, last: i64, every: Duration) -> Duration {
    let passed = now.checked_sub(last).and_then(|s| u64::try_from(s).ok());
    match passed {
        Some(passed) if last != NEVER => every.saturating_sub(Duration::from_secs(passed)),
        _ => Duration::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const WEEK: Duration = Duration::from_hours(7 * 24);
    /// Some moment in 2026.
    const NOW: i64 = 1_790_000_000;

    /// `days` days in seconds.
    fn days(n: i64) -> i64 {
        n * 24 * 60 * 60
    }

    #[test]
    fn a_first_look_and_one_a_week_old_are_due_at_once() {
        assert_eq!(first_wait(NOW, NEVER, WEEK), Duration::ZERO);
        assert_eq!(first_wait(NOW, NOW - days(7), WEEK), Duration::ZERO);
        assert_eq!(first_wait(NOW, NOW - days(400), WEEK), Duration::ZERO);
    }

    #[test]
    fn a_younger_one_waits_for_the_rest_of_the_week() {
        let left = first_wait(NOW, NOW - days(2), WEEK);
        assert_eq!(left, Duration::from_hours(5 * 24));
        assert_eq!(first_wait(NOW, NOW, WEEK), WEEK);
    }

    #[test]
    fn a_clock_that_went_back_looks_once_now_instead_of_waiting_for_the_old_date() {
        assert_eq!(first_wait(NOW, NOW + days(4000), WEEK), Duration::ZERO);
        assert_eq!(first_wait(i64::MIN, NOW, WEEK), Duration::ZERO);
    }

    proptest! {
        /// Whatever the clock says, the look comes within `every`.
        #[test]
        fn no_clock_puts_a_look_off_past_its_week(now in any::<i64>(), last in any::<i64>()) {
            prop_assert!(first_wait(now, last, WEEK) <= WEEK);
        }
    }
}
