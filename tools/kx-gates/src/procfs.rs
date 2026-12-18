//! What Linux's /proc tells of a process for G8 on Linux (P15, ADR-0070): its private memory from `smaps_rollup` and
//! its CPU time from `stat`, as proc(5) lays them out. Pure, so tested on every system.
#![cfg(any(target_os = "linux", test))]

use kx_module_api::MS_PER_S;

/// The `smaps_rollup` fields of the pages a process made in memory, which no file holds, and of those swapped out.
const ANON: &str = "Anonymous:";
const SWAP: &str = "Swap:";
/// Bytes in one of the kB /proc counts in, and in one MB as spec §10 counts.
const KB: f64 = 1024.0;
const MB: f64 = 1_000_000.0;
/// Where user and system time stand among `stat`'s fields after the program's name: fields 14 and 15, counted from
/// the state, field 3.
const UTIME_AT: usize = 11;
const STIME_AT: usize = 12;

/// A process's private memory in MB: the pages it made in memory (`resident_mb`, as Windows' private working set,
/// which leaves out code read from disk) and those plus the swapped ones (`committed_mb`, as Windows' private commit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Private {
    /// The pages it made, in memory.
    pub resident_mb: f64,
    /// Those plus the swapped ones.
    pub committed_mb: f64,
}

/// The private memory a `smaps_rollup` text tells; none without its line of made pages.
pub fn private(rollup: &str) -> Option<Private> {
    let anon = kb(rollup, ANON)?;
    let swap = kb(rollup, SWAP).unwrap_or_default();
    Some(Private {
        resident_mb: mb_of(anon),
        committed_mb: mb_of(anon + swap),
    })
}

/// The kB of the line that starts with `field`.
fn kb(text: &str, field: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with(field))?;
    line[field.len()..].split_whitespace().next()?.parse().ok()
}

/// `kb` in MB.
#[allow(
    clippy::cast_precision_loss,
    reason = "A process's kB are far below 2^53."
)]
fn mb_of(kb: u64) -> f64 {
    kb as f64 * KB / MB
}

/// The CPU time a `stat` text tells, in clock ticks of user and system time; the program's name, in brackets, may
/// hold spaces and brackets, so the fields are counted after its last one.
pub fn ticks(stat: &str) -> Option<u64> {
    let (_, rest) = stat.rsplit_once(')')?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let at = |i: usize| fields.get(i)?.parse::<u64>().ok();
    Some(at(UTIME_AT)? + at(STIME_AT)?)
}

/// `ticks` of CPU time in ms at `per_s` ticks a second; none at no rate.
#[allow(clippy::cast_precision_loss, reason = "Ticks are far below 2^53.")]
pub fn cpu_ms(ticks: u64, per_s: u32) -> Option<f64> {
    (per_s > 0).then(|| ticks as f64 * f64::from(MS_PER_S) / f64::from(per_s))
}

#[cfg(test)]
mod tests;
