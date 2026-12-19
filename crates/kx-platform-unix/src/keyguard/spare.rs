//! The spare wrap key (ADR-0097): where the key store is missing or locked, a wrap key in a file only this user can read
//! stands in, in a folder only this user can open. Whoever can read the disk can read it too.

#[cfg(unix)]
mod disk;

use super::{Fault, WrapKey};
use crate::folder::private;
use kx_crypto::KEY_LEN;
use serde::Deserialize;
use std::path::PathBuf;

/// The spare's file, the draft it is written to first, and the modes of its folder and file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpareTable {
    file: String,
    draft: String,
    dir_mode: u32,
    file_mode: u32,
}

impl SpareTable {
    /// The folder mode: this user's alone.
    #[must_use]
    pub const fn dir_mode(&self) -> u32 {
        self.dir_mode
    }

    /// The file mode: this user's alone.
    #[must_use]
    pub const fn file_mode(&self) -> u32 {
        self.file_mode
    }

    /// Whether the draft and the file differ, so a draft never replaces the spare.
    #[must_use]
    pub fn apart(&self) -> bool {
        !self.file.is_empty() && !self.draft.is_empty() && self.file != self.draft
    }
}

/// The spare key file in the data folder `data`, as `table` names it.
#[derive(Clone, Debug)]
pub struct Spare {
    data: PathBuf,
    table: SpareTable,
}

impl Spare {
    /// The spare in data folder `data`.
    #[must_use]
    pub const fn new(data: PathBuf, table: SpareTable) -> Self {
        Self { data, table }
    }
}

/// Whether the spare stands in for `fault`: no store, or one that is locked.
#[must_use]
pub const fn spared(fault: Fault) -> bool {
    matches!(
        fault,
        Fault::NoService | Fault::NoCollection | Fault::Locked
    )
}

/// The wrap key for a new data key: the store's, else the spare's when the store is missing or locked.
///
/// # Errors
/// The store's fault for any other, else the spare's.
pub fn wrapping(
    store: Result<WrapKey, Fault>,
    spare: impl FnOnce() -> Result<WrapKey, Fault>,
) -> Result<WrapKey, Fault> {
    match store {
        Err(fault) if spared(fault) => {
            tracing::debug!(?fault, "the spare key file stands in for the key store");
            spare()
        }
        got => got,
    }
}

/// The wrap keys to try, the store's then the spare's, and whether the store answered, so a key none opens is
/// `Refused` only then.
///
/// # Errors
/// The store's fault when it gave no key and the spare none either.
pub fn opening(
    store: Result<Vec<WrapKey>, Fault>,
    spare: impl FnOnce() -> Result<Option<WrapKey>, Fault>,
) -> Result<(Vec<WrapKey>, bool), Fault> {
    let (mut keys, answered, fault) = match store {
        Ok(keys) => (keys, true, Fault::NoItem),
        Err(Fault::NoItem) => (Vec::new(), true, Fault::NoItem),
        Err(fault) if spared(fault) => (Vec::new(), false, fault),
        Err(fault) => return Err(fault),
    };
    match spare() {
        Ok(key) => keys.extend(key),
        Err(refused) => tracing::debug!(?refused, "the spare key file was refused"),
    }
    if keys.is_empty() {
        Err(fault)
    } else {
        Ok((keys, answered))
    }
}

/// True when a file of `len` bytes with `mode`, owned by `owner`, is a plain file of user `me`'s with no permission
/// beyond `want`, holding one key.
fn alone(is_file: bool, mode: u32, owner: u32, me: u32, want: u32, len: u64) -> bool {
    private(is_file, mode, owner, me, want) && usize::try_from(len) == Ok(KEY_LEN)
}

#[cfg(test)]
mod tests;
