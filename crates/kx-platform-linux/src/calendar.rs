//! The local calendar on Linux (P15): the system clock's moment and the time zone's offset at a moment, summer time
//! included, through the C library's `localtime_r`. The sums are pure and tested everywhere; only `LinuxCalendar` calls
//! the C library, which reads the zone once, at its first use.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux calendar runs these sums; tests cover them everywhere."
    )
)]

use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "linux")]
pub use linux::LinuxCalendar;

/// Milliseconds in one second.
const MS_PER_S: i64 = 1000;
/// Seconds in one minute.
const S_PER_MIN: i64 = 60;

/// Unix milliseconds of the system clock's `now`, rounded down; one before the epoch reads as 0.
fn unix_ms(now: SystemTime) -> i64 {
    let since = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
}

/// The whole second that holds Unix milliseconds `ms`, rounded towards the past.
fn second_of(ms: i64) -> i64 {
    ms.div_euclid(MS_PER_S)
}

/// The offset east of UTC in whole minutes from the C library's offset in seconds, rounded to the nearest minute.
fn offset_min(gmtoff_s: i64) -> i16 {
    let min = gmtoff_s.saturating_add(S_PER_MIN / 2).div_euclid(S_PER_MIN);
    i16::try_from(min).unwrap_or_default()
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{offset_min, second_of, unix_ms};
    use kx_module_api::ports::{Calendar, Date, LocalTime};
    use std::mem::MaybeUninit;
    use std::time::SystemTime;

    /// What a clock the C library could not hold reads as: the epoch in UTC.
    const LOST: LocalTime = LocalTime {
        unix_ms: 0,
        date: Date::EPOCH,
        hour: 0,
        minute: 0,
        offset_min: 0,
    };

    /// The Linux calendar: the system clock, in the time zone the system or `TZ` sets.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct LinuxCalendar;

    impl Calendar for LinuxCalendar {
        fn now(&self) -> LocalTime {
            self.local(unix_ms(SystemTime::now())).unwrap_or(LOST)
        }

        fn local(&self, unix_ms: i64) -> Option<LocalTime> {
            LocalTime::at(unix_ms, offset_min(gmtoff(second_of(unix_ms))?))
        }
    }

    /// The local zone's offset east of UTC in seconds at Unix second `second`, summer time included; none past the C
    /// library's clock, which is 32-bit on some systems.
    #[allow(unsafe_code, reason = "One C library call that fills a local.")]
    fn gmtoff(second: i64) -> Option<i64> {
        let time = libc::time_t::try_from(second).ok()?;
        let mut tm = MaybeUninit::<libc::tm>::uninit();
        // SAFETY: both pointers name live locals; `localtime_r` fills `tm` or returns null, and keeps neither.
        let filled = unsafe { libc::localtime_r(&raw const time, tm.as_mut_ptr()) };
        if filled.is_null() {
            return None;
        }
        // SAFETY: `localtime_r` returned non-null, so it filled every field of `tm`.
        let tm = unsafe { tm.assume_init() };
        Some(tm.tm_gmtoff)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_clock_reads_in_whole_milliseconds_and_the_past_reads_as_the_epoch() {
        let at = UNIX_EPOCH + Duration::from_micros(1_700_000_000_123_999);
        assert_eq!(unix_ms(at), 1_700_000_000_123);
        assert_eq!(unix_ms(UNIX_EPOCH - Duration::from_secs(1)), 0);
    }

    #[test]
    fn a_moment_falls_in_the_second_that_holds_it() {
        assert_eq!(second_of(1_999), 1);
        assert_eq!(second_of(0), 0);
        assert_eq!(second_of(-1), -1, "before the epoch rounds to the past");
        assert_eq!(second_of(-1_000), -1);
    }

    #[test]
    fn offsets_round_to_whole_minutes_east_above_zero() {
        assert_eq!(offset_min(3_600), 60, "Paris in winter");
        assert_eq!(offset_min(-18_000), -300, "New York in winter");
        assert_eq!(offset_min(19_800), 330, "India");
        assert_eq!(offset_min(20_700), 345, "Nepal");
        assert_eq!(offset_min(-561), -9, "Paris before 1911: -9 min 21 s");
        assert_eq!(offset_min(i64::MAX / 2), 0, "nonsense reads as UTC");
        assert_eq!(offset_min(i64::MAX), 0, "never overflows");
    }

    #[cfg(target_os = "linux")]
    mod linux {
        use super::super::LinuxCalendar;
        use kx_module_api::ports::Calendar;

        #[test]
        fn now_is_after_2026_and_its_offset_is_the_one_in_force_then() {
            let now = LinuxCalendar.now();
            assert!(now.date.year() >= 2026, "{now:?}");
            assert_eq!(LinuxCalendar.local(now.unix_ms), Some(now));
        }

        /// The offset `date` shows now, such as `+0100`, in minutes east of UTC.
        fn date_offset() -> i16 {
            let out = std::process::Command::new("date")
                .arg("+%z")
                .output()
                .unwrap();
            let text = String::from_utf8(out.stdout).unwrap();
            let (sign, digits) = text.trim().split_at(1);
            let (hours, minutes) = digits.split_at(2);
            let min = hours.parse::<i16>().unwrap() * 60 + minutes.parse::<i16>().unwrap();
            if sign == "-" { -min } else { min }
        }

        #[test]
        fn the_offset_now_is_the_one_date_shows() {
            assert_eq!(LinuxCalendar.now().offset_min, date_offset());
        }
    }
}
