//! Hook timing: the deadline timer's rounding, an event's own time, and the shared histogram of callback times.

use kx_module_api::{Mono, US_PER_MS};

pub(crate) use kx_platform::Histogram;

/// One extra ms, so the deadline timer never fires early.
const ROUND_UP_MS: u64 = 1;

/// Milliseconds from `now` until `due`, plus one so the timer never fires early; a past deadline gives 1 ms.
pub(crate) fn timer_ms(due: Mono, now: Mono) -> u32 {
    let ms = due.as_us().saturating_sub(now.as_us()) / u64::from(US_PER_MS);
    u32::try_from(ms.saturating_add(ROUND_UP_MS)).unwrap_or(u32::MAX)
}

/// When an event stamped `time` happened, seen at `now` while Windows' tick count reads `tick`, and how many ms it
/// waited for the hook (P1's `event_time`). A stamp ahead of the tick count reads as no wait.
pub(crate) fn event_at(now: Mono, tick: u32, time: u32) -> (Mono, u32) {
    let waited = u32::try_from(tick.wrapping_sub(time).cast_signed()).unwrap_or(0);
    let us = u64::from(waited) * u64::from(US_PER_MS);
    (Mono::from_us(now.as_us().saturating_sub(us)), waited)
}
