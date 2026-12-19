//! The away watch on Linux (P15, ADR-0042 decision 9): logind tells when this session locks or unlocks and when the
//! PC sleeps or wakes, so a dictation stops and wipes its sound. The table and the notes it gives are pure and tested
//! everywhere; the bus side is Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux watch follows logind; tests cover the rules everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod logind;

#[cfg(target_os = "linux")]
pub use logind::LinuxAway;

use kx_module_api::ports::SessionNote;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("away.toml");

/// The shipped table; a test proves it reads, and without it the watch is unavailable.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The away table (`away.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    wait_ms: u64,
    logind: Logind,
    properties: Properties,
}

impl Table {
    /// The longest wait for logind.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }
}

/// logind's names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Logind {
    bus: String,
    manager: String,
    own: String,
    session: String,
    manager_interface: String,
    get_session: String,
    sleep: String,
}

/// The standard properties interface's names, and the session's properties read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Properties {
    interface: String,
    get: String,
    changed: String,
    id: String,
    locked: String,
}

/// The note a change of the lock flag gives: locked or unlocked.
fn lock_note(locked: bool) -> SessionNote {
    if locked {
        SessionNote::Locked
    } else {
        SessionNote::Unlocked
    }
}

/// The note a sleep signal gives: going to sleep before, woke after.
fn sleep_note(start: bool) -> SessionNote {
    if start {
        SessionNote::Sleeping
    } else {
        SessionNote::Woke
    }
}

#[cfg(test)]
mod tests;
