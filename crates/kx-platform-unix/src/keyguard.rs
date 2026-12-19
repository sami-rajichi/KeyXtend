//! The data keys' guard on Linux and macOS: one item in the system's key store holds a random wrap key that seals each
//! data key. It never asks the user, so a missing or locked store is `Unavailable`, unless the adapter keeps a spare
//! (ADR-0097). Each system's own calls sit in its adapter.

mod desk;
mod spare;

pub use desk::Desk;
pub use spare::{Spare, SpareTable, opening, spared, wrapping};

use kx_crypto::{CryptoError, GuardError, KEY_LEN, OsRandom, Zeroizing, open, seal};
use kx_module_api::ports::Random;

/// A wrap key, on the heap so moves never copy it, and wiped when dropped.
pub type WrapKey = Box<Zeroizing<[u8; KEY_LEN]>>;

/// Why the key store gave no wrap key.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// No key store runs.
    NoService,
    /// No keyring or keychain under the table's name; making one would ask the user.
    NoCollection,
    /// The store or an item is locked; unlocking would ask the user.
    Locked,
    /// The user dismissed a prompt the store showed.
    Dismissed,
    /// No answer came within the table's wait.
    Slow,
    /// No item holds a wrap key: none was made here, or it was deleted.
    NoItem,
    /// Anything else the store said.
    Other,
}

/// How a fault reads to the sealed files: only a missing wrap key is `Refused`, as no key wrapped before can open.
const fn guard_error(fault: Fault) -> GuardError {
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
#[must_use]
pub fn wrap_key(bytes: &[u8]) -> Option<WrapKey> {
    let bytes: &[u8; KEY_LEN] = bytes.try_into().ok()?;
    let mut key: WrapKey = Box::new(Zeroizing::new([0; KEY_LEN]));
    key.copy_from_slice(bytes);
    Some(key)
}

/// A new random wrap key from the app's random source.
///
/// # Errors
/// `Other` when the system gives no random bytes.
pub fn new_wrap_key() -> Result<WrapKey, Fault> {
    let mut key: WrapKey = Box::new(Zeroizing::new([0; KEY_LEN]));
    OsRandom.fill(&mut key[..]).map_err(|_| Fault::Other)?;
    Ok(key)
}

/// `key` sealed under `wrap`, bound to `aad`.
///
/// # Errors
/// `Refused` for a key too large to seal.
pub fn sealed(wrap: &WrapKey, aad: &[u8], key: &[u8]) -> Result<Vec<u8>, GuardError> {
    seal(wrap, aad, key).map_err(|e| match e {
        CryptoError::TooLarge => GuardError::Refused,
        _ => GuardError::Unavailable,
    })
}

/// The key the first of `keys` opens `wrapped` to, bound to `aad`.
///
/// # Errors
/// `Refused` when none opens it.
pub fn opened(
    keys: &[WrapKey],
    aad: &[u8],
    wrapped: &[u8],
) -> Result<Zeroizing<Vec<u8>>, GuardError> {
    keys.iter()
        .find_map(|wrap| open(wrap, aad, wrapped).ok())
        .ok_or(GuardError::Refused)
}

#[cfg(test)]
mod tests;
