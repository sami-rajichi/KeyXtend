//! Folders and links on Linux (P15): the XDG `OpenURI` portal opens them in the user's own file manager and browser, so
//! nothing starts as our child. The folder rule is `kx_platform::folder`'s, shared with Windows; the table and the
//! answer mapping are pure and tested everywhere, and the disk and portal calls are Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux portal reads this table; tests cover it everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod portal;

#[cfg(target_os = "linux")]
pub use portal::{LinuxFolderReveal, LinuxReveal, LinuxWebLink};

use kx_module_api::ports::LinkError;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("open.toml");

/// The shipped table; a test proves it reads, and one that does not leaves every ask refused.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The open table (`open.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    portal: Portal,
    no_portal: Vec<String>,
    away: Vec<u32>,
    codes: Codes,
    wait_ms: u64,
}

/// The `OpenURI` portal's names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Portal {
    bus: String,
    path: String,
    interface: String,
    uri: String,
    file: String,
    parent: String,
}

/// The refusal codes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    lost: i32,
    refused: i32,
}

impl Table {
    /// Each portal call's limit.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// True when the bus's error `name` means no portal runs, or one too old for the call.
    fn no_portal(&self, name: &str) -> bool {
        self.no_portal.iter().any(|n| n == name)
    }

    /// True when the file system with magic number `kind` is off a fixed local disk.
    fn away(&self, kind: u32) -> bool {
        self.away.contains(&kind)
    }
}

/// What the portal answered an ask.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Sent {
    /// It took the ask.
    Taken,
    /// No portal runs, or it lacks the call.
    NoPortal,
    /// No session bus, or no answer within the wait.
    Lost,
    /// The portal said no.
    Refused,
}

impl Sent {
    /// The link's answer: no portal or bus is `Unavailable`, as no browser can be reached.
    fn link(self, t: &Table) -> Result<(), LinkError> {
        match self {
            Self::Taken => Ok(()),
            Self::NoPortal | Self::Lost => Err(LinkError::Unavailable),
            Self::Refused => Err(LinkError::Refused(t.codes.refused)),
        }
    }

    /// The code a folder's refusal carries; `None` once the portal took it.
    fn code(self, t: &Table) -> Option<i32> {
        match self {
            Self::Taken => None,
            Self::NoPortal | Self::Lost => Some(t.codes.lost),
            Self::Refused => Some(t.codes.refused),
        }
    }
}

#[cfg(test)]
mod tests;
