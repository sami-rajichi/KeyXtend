//! The session bus: a call as the tables name it, and on Linux the connection it goes over.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only Linux makes a call; tests read the tables everywhere."
    )
)]

#[cfg(target_os = "linux")]
pub(crate) mod name;
#[cfg(target_os = "linux")]
mod session;

#[cfg(target_os = "linux")]
pub(crate) use session::Bus;

use serde::Deserialize;

/// A D-Bus method, by the names it is reached at.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Ask {
    pub bus: String,
    pub path: String,
    pub interface: String,
    pub method: String,
}
