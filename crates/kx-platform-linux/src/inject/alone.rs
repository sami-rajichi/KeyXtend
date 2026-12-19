//! A key the desktop itself acts on when tapped alone, Super: GNOME and KDE ignore it while a mouse button is down, so
//! one clicked on the keyboard goes once that click ends (P15).

#[cfg(target_os = "linux")]
mod tap;

#[cfg(target_os = "linux")]
pub(super) use tap::tap;

use kx_module_api::ports::Scan;
use serde::Deserialize;
use std::time::Duration;

/// The keys the desktop acts on alone, and the wait for the click that pressed one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Alone {
    pub keys: Vec<u16>,
    pub poll_ms: u64,
    pub limit_ms: u64,
}

impl Alone {
    /// True when `key` alone waits for the click to end.
    pub(super) fn waits(&self, key: Scan) -> bool {
        self.keys.contains(&key.code())
    }

    /// Asks `down` each poll until no mouse button is, waiting by `wait`; false when the limit passed first.
    pub(super) fn released(&self, down: impl Fn() -> bool, wait: impl Fn(Duration)) -> bool {
        let polls = self.limit_ms / self.poll_ms.max(1);
        for _ in 0..polls {
            if !down() {
                return true;
            }
            wait(Duration::from_millis(self.poll_ms));
        }
        !down()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inject::TABLE;
    use std::cell::Cell;

    /// Super's scan code, as the board sends it.
    const SUPER: Scan = Scan::new(0xE05B);

    fn alone() -> &'static Alone {
        &TABLE.as_ref().unwrap().alone
    }

    #[test]
    fn super_waits_for_the_click_and_a_letter_does_not() {
        assert!(alone().waits(SUPER));
        assert!(!alone().waits(Scan::new(0x1E)));
        assert!(alone().poll_ms > 0 && alone().limit_ms > alone().poll_ms);
    }

    #[test]
    fn the_key_goes_once_the_button_is_up_and_never_past_the_limit() {
        let (asked, waited) = (Cell::new(0), Cell::new(Duration::ZERO));
        let wait = |d| waited.set(waited.get() + d);
        let down_twice = || {
            asked.set(asked.get() + 1);
            asked.get() <= 2
        };
        assert!(alone().released(down_twice, wait));
        assert_eq!(waited.get(), Duration::from_millis(2 * alone().poll_ms));
        waited.set(Duration::ZERO);
        assert!(!alone().released(|| true, wait), "held past the limit");
        assert_eq!(waited.get(), Duration::from_millis(alone().limit_ms));
    }
}
