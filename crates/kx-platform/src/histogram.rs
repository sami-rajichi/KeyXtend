//! A pointer hook's callback times in fixed buckets of atomics, so recording never allocates, locks or waits; the
//! Windows and Linux hooks read their p99 from it.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Each bucket's width, in µs: fine enough to read a p99 well under 1 ms.
const BUCKET_US: u64 = 10;
/// Buckets: 2 ms in steps of `BUCKET_US`; the last one also takes every longer callback.
const BUCKETS: usize = 200;
/// The percentile `p99` reads, out of `PERCENT`.
const PERCENTILE: u64 = 99;
/// The whole, for `PERCENTILE`.
const PERCENT: u64 = 100;

/// Callback times in fixed buckets.
pub struct Histogram {
    buckets: [AtomicU64; BUCKETS],
    max_us: AtomicU32,
}

impl Histogram {
    /// An empty histogram.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buckets: [const { AtomicU64::new(0) }; BUCKETS],
            max_us: AtomicU32::new(0),
        }
    }

    /// Counts one callback that took `us` µs.
    pub fn record(&self, us: u64) {
        let index = usize::try_from(us / BUCKET_US).map_or(BUCKETS - 1, |i| i.min(BUCKETS - 1));
        if let Some(bucket) = self.buckets.get(index) {
            bucket.fetch_add(1, Ordering::Relaxed);
        }
        let us = u32::try_from(us).unwrap_or(u32::MAX);
        self.max_us.fetch_max(us, Ordering::Relaxed);
    }

    /// The longest callback, in µs.
    pub fn max_us(&self) -> u32 {
        self.max_us.load(Ordering::Relaxed)
    }

    /// The 99th percentile in µs: the upper edge of its bucket, never above the longest callback; 0 with no samples.
    pub fn p99(&self) -> u32 {
        let counts = self.buckets.each_ref().map(|b| b.load(Ordering::Relaxed));
        let total: u64 = counts.iter().sum();
        let rank = total.saturating_mul(PERCENTILE).div_ceil(PERCENT);
        let mut seen = 0u64;
        for (index, count) in counts.iter().enumerate() {
            seen = seen.saturating_add(*count);
            if *count > 0 && seen >= rank {
                return edge(index).min(self.max_us());
            }
        }
        0
    }
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

/// The upper edge of bucket `index` in µs; the last bucket has none.
fn edge(index: usize) -> u32 {
    if index + 1 >= BUCKETS {
        return u32::MAX;
    }
    let edge = u64::try_from(index + 1).map_or(u64::MAX, |n| n.saturating_mul(BUCKET_US));
    u32::try_from(edge).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::Histogram;

    /// A callback well inside the budget, and one far past it.
    const FAST_US: u64 = 25;
    const SLOW_US: u64 = 900;

    #[test]
    fn the_p99_reads_the_fast_range_until_one_in_a_hundred_is_slow() {
        let fill = |fast: u64, slow: u64| {
            let h = Histogram::new();
            (0..fast).for_each(|_| h.record(FAST_US));
            (0..slow).for_each(|_| h.record(SLOW_US));
            h
        };
        let ok = fill(990, 10);
        assert!(
            ok.p99() > 0 && u64::from(ok.p99()) <= FAST_US * 2,
            "{}",
            ok.p99()
        );
        assert_eq!(u64::from(ok.max_us()), SLOW_US);
        let slow = fill(990, 20);
        assert!(u64::from(slow.p99()) >= SLOW_US, "{}", slow.p99());
        assert_eq!(Histogram::new().p99(), 0, "no samples");
    }

    #[test]
    fn a_p99_past_the_last_bucket_reads_the_longest_callback() {
        let h = Histogram::new();
        h.record(FAST_US);
        h.record(50_000);
        assert_eq!((h.p99(), h.max_us()), (50_000, 50_000));
    }
}
