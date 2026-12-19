//! A run's numbers, through atomics so `stats` never waits on the hook's thread; never a point or a key.

use kx_module_api::ports::HookStats;
use kx_platform::Histogram;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// The counters the hook's thread writes and any thread reads.
#[derive(Default)]
pub(super) struct Stats {
    events: AtomicU64,
    times: Histogram,
    send_errors: AtomicU32,
}

impl Stats {
    /// Counts an event the engine decided in `us` µs.
    pub(super) fn timed(&self, us: u64) {
        self.events.fetch_add(1, Ordering::Relaxed);
        self.times.record(us);
    }

    /// Counts a frame the kernel refused on a copy.
    pub(super) fn send_failed(&self) {
        self.send_errors.fetch_add(1, Ordering::Relaxed);
    }

    /// The numbers so far; the fields only Windows' hooks know stay zero.
    pub(super) fn now(&self) -> HookStats {
        HookStats {
            events: self.events.load(Ordering::Relaxed),
            p99_us: self.times.p99(),
            max_us: self.times.max_us(),
            send_errors: self.send_errors.load(Ordering::Relaxed),
            ..HookStats::default()
        }
    }
}
