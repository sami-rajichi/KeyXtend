//! The places table: the cloud folders, the drive types listed, the attributes that hide an entry and the error codes,
//! read and checked from `places.toml`. The limits and temp names are `kx_platform::places`'.

use crate::disk::shown;
use kx_module_api::ports::{PlaceError, PlaceKind};
use kx_platform::places::Cloud;
use serde::Deserialize;
use std::io;
use std::path::Path;
use thiserror::Error;

/// Why the places table is unusable.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub(super) enum TableError {
    /// The table is not TOML of the expected shape, or names a key it does not know.
    #[error("the places table does not parse: {0}")]
    Parse(String),
    /// A list or value is empty, a name is no plain name, or a cloud folder has no single base.
    #[error("the places table has an empty value, a bad name or a cloud folder without one base")]
    Bad,
}

/// The places table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    /// A labelled drive's name, with `LABEL` and `DRIVE` in it.
    labelled: String,
    /// File attributes that hide an entry.
    hidden: Vec<u32>,
    drives: Types,
    errors: Codes,
    /// The cloud folders, in the order offered.
    pub(super) cloud: Vec<Cloud>,
}

/// `GetDriveTypeW`'s types by the kind of place they become.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Types {
    /// Removable drives, which are suggested.
    removable: Vec<u32>,
    /// Fixed drives, which only the folder list shows.
    fixed: Vec<u32>,
    /// Network drives, which only the folder list shows and nothing else touches.
    remote: Vec<u32>,
}

/// Windows error codes by the port error they become.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    /// The place is gone.
    missing: Vec<i32>,
    /// The drive has no room.
    full: Vec<i32>,
    /// The system refused the write.
    read_only: Vec<i32>,
}

/// Stands for a drive's label in `labelled`.
const LABEL: &str = "{label}";
/// Stands for a drive's letter in `labelled`.
const DRIVE: &str = "{drive}";

impl Table {
    /// Reads and checks the table in `text`.
    pub(super) fn parse(text: &str) -> Result<Self, TableError> {
        let t: Self = toml::from_str(text).map_err(|e| TableError::Parse(e.to_string()))?;
        let lists = [
            &t.drives.removable,
            &t.drives.fixed,
            &t.drives.remote,
            &t.hidden,
        ];
        let codes = [&t.errors.missing, &t.errors.full, &t.errors.read_only];
        let empty = lists.iter().any(|l| l.is_empty()) || codes.iter().any(|l| l.is_empty());
        let labelled = t.labelled.contains(LABEL) && t.labelled.contains(DRIVE);
        let clouds = !t.cloud.is_empty() && t.cloud.iter().all(Cloud::valid);
        if empty || !labelled || !clouds {
            return Err(TableError::Bad);
        }
        Ok(t)
    }

    /// The kind of place a drive of `GetDriveTypeW` type `code` is; `None` for a type not listed.
    pub(super) fn kind(&self, code: u32) -> Option<PlaceKind> {
        if self.drives.removable.contains(&code) {
            Some(PlaceKind::Removable)
        } else if self.drives.fixed.contains(&code) || self.drives.remote.contains(&code) {
            Some(PlaceKind::Drive)
        } else {
            None
        }
    }

    /// Whether `GetDriveTypeW` type `code` is a network drive.
    pub(super) fn remote(&self, code: u32) -> bool {
        self.drives.remote.contains(&code)
    }

    /// Whether an entry with `attributes` stays out of the lists.
    pub(super) fn hides(&self, attributes: u32) -> bool {
        self.hidden.iter().any(|bit| attributes & bit != 0)
    }

    /// The name of the drive whose root is `root`, with its `label` when it has one.
    pub(super) fn drive_name(&self, root: &Path, label: &str) -> String {
        let letter = shown(&root.to_string_lossy());
        if label.is_empty() {
            return letter;
        }
        // The label goes in last, so text in it is never taken for a stand-in.
        self.labelled.replace(DRIVE, &letter).replace(LABEL, label)
    }

    /// The port error `e` becomes.
    pub(super) fn error(&self, e: &io::Error) -> PlaceError {
        let has = |list: &[i32]| e.raw_os_error().is_some_and(|c| list.contains(&c));
        if has(&self.errors.missing) {
            PlaceError::Missing
        } else if has(&self.errors.full) {
            PlaceError::Full
        } else if has(&self.errors.read_only) {
            PlaceError::ReadOnly
        } else {
            PlaceError::Io
        }
    }
}

#[cfg(test)]
mod tests;
