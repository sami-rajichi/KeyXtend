//! The data keys' guard on Linux (P15): the wrap key of `kx_platform_unix::keyguard`, kept in one Secret Service item,
//! or in the spare key file while that store is missing or locked (ADR-0097).
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux guard reaches the Secret Service; tests cover the rest everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod secret;

#[cfg(target_os = "linux")]
pub use secret::LinuxKeyGuard;

use kx_platform_unix::keyguard::SpareTable;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("keyguard.toml");

/// The shipped table; tests prove it parses, and one that does not leaves the guard unavailable.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The item's place, name and attributes, the bus's answers for no service, how long a call may take, the rest after a
/// slow one, and the spare.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    collection: String,
    label: String,
    aad: String,
    no_service: Vec<String>,
    wait_ms: u64,
    rest_ms: u64,
    attributes: BTreeMap<String, String>,
    spare: SpareTable,
}

impl Table {
    /// The longest a caller waits for the Secret Service, and each bus call's limit.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// How long a Secret Service that let a wait run out is left alone.
    fn rest(&self) -> Duration {
        Duration::from_millis(self.rest_ms)
    }
}

#[cfg(test)]
mod tests;
