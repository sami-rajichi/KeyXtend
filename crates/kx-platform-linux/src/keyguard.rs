//! The data keys' guard on Linux (P15): one Secret Service item holds a random wrap key that seals each data key.
//! It never asks the user, so no service or a locked keyring is `Unavailable` and each sealed store keeps memory alone.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux guard reaches the Secret Service; tests cover the rest everywhere."
    )
)]

mod desk;
#[cfg(target_os = "linux")]
mod secret;

#[cfg(target_os = "linux")]
pub use secret::LinuxKeyGuard;

use kx_crypto::{CryptoError, GuardError, KEY_LEN, Zeroizing, open, seal};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("keyguard.toml");

/// The shipped table; tests prove it parses, and one that does not leaves the guard unavailable.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The item's place, name and attributes, the bus's answers for no service, and how long a call may take.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    collection: String,
    label: String,
    aad: String,
    no_service: Vec<String>,
    wait_ms: u64,
    attributes: BTreeMap<String, String>,
}

impl Table {
    /// The longest a caller waits for the Secret Service, and each bus call's limit.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }
}

/// A wrap key, on the heap so moves never copy it, and wiped when dropped.
type WrapKey = Box<Zeroizing<[u8; KEY_LEN]>>;

/// Why the Secret Service gave no wrap key.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Fault {
    /// No session bus, or no Secret Service on it.
    NoService,
    /// No collection under the alias; making one would ask the user.
    NoCollection,
    /// The collection or an item is locked; unlocking would ask the user.
    Locked,
    /// The user dismissed a prompt the service showed.
    Dismissed,
    /// No answer came within the table's wait.
    Slow,
    /// No item holds a wrap key: none was made here, or it was deleted.
    NoItem,
    /// Anything else the service or the bus said.
    Other,
}

/// How a fault reads to the sealed files: only a missing wrap key is `Refused`, as no key wrapped before can open.
fn guard_error(fault: Fault) -> GuardError {
    match fault {
        Fault::NoItem => GuardError::Refused,
        Fault::NoService
        | Fault::NoCollection
        | Fault::Locked
        | Fault::Dismissed
        | Fault::Slow
        | Fault::Other => GuardError::Unavailable,
    }
}

/// The wrap key `bytes` hold, when they are exactly one key long.
fn wrap_key(bytes: &[u8]) -> Option<WrapKey> {
    let bytes: &[u8; KEY_LEN] = bytes.try_into().ok()?;
    let mut key: WrapKey = Box::new(Zeroizing::new([0; KEY_LEN]));
    key.copy_from_slice(bytes);
    Some(key)
}

/// `key` sealed under `wrap`, bound to `aad`; a key too large to seal is `Refused`.
fn sealed(wrap: &WrapKey, aad: &[u8], key: &[u8]) -> Result<Vec<u8>, GuardError> {
    seal(wrap, aad, key).map_err(|e| match e {
        CryptoError::TooLarge => GuardError::Refused,
        _ => GuardError::Unavailable,
    })
}

/// The key the first of `keys` opens `wrapped` to, bound to `aad`; `Refused` when none does.
fn opened(keys: &[WrapKey], aad: &[u8], wrapped: &[u8]) -> Result<Zeroizing<Vec<u8>>, GuardError> {
    keys.iter()
        .find_map(|wrap| open(wrap, aad, wrapped).ok())
        .ok_or(GuardError::Refused)
}

#[cfg(test)]
mod tests;
