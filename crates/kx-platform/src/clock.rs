//! The standard library's monotonic clock, for systems whose adapter reads no clock of its own.

use kx_module_api::{Clock, Mono};
use std::time::Instant;

/// Monotonic time since the clock was made; its copies share that start, so their points compare.
#[derive(Clone, Copy, Debug)]
pub struct SteadyClock {
    start: Instant,
}

impl SteadyClock {
    /// A clock whose start is now.
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SteadyClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SteadyClock {
    fn now(&self) -> Mono {
        Mono::default().saturating_add(self.start.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_never_goes_back_and_copies_share_the_start() {
        let clock = SteadyClock::new();
        let copy = clock;
        let (first, later) = (clock.now(), copy.now());
        assert!(later >= first, "{first:?} then {later:?}");
        assert!(clock.now() >= later);
    }

    #[test]
    fn a_new_clock_starts_near_zero() {
        let clock = SteadyClock::default();
        assert!(clock.now() < Mono::from_us(u64::from(u32::MAX)));
    }
}
