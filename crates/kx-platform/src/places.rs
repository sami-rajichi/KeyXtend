//! The OS-neutral half of the backup box's places (ADR-0038 decision 7): the cloud folders found, the folder list, the
//! boxes found, capped reads and writes in one step, with the limits and temp names every system shares. An adapter
//! says which drives there are, which entries hide and what an error means (`Host`), and no path is logged or printed.

mod file;
mod list;
mod paths;
mod port;
mod rules;

pub use port::DiskPlaces;
pub use rules::{Cloud, Rules, one_name};

use kx_module_api::ports::{PlaceError, PlaceKind};
use std::borrow::Cow;
use std::fs::{DirEntry, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// A drive an adapter lists. It has no `Debug`, as a label may name the user.
#[derive(Clone)]
pub struct Drive {
    /// `Removable`, which is suggested; any other kind only leads the folder list.
    pub kind: PlaceKind,
    /// Whether another machine or a program serves it; such a drive only leads the folder list, so a lost one never
    /// stalls a suggestion or a find.
    pub remote: bool,
    /// Its root, such as `E:\` or `/media/alex/STICK`.
    pub root: PathBuf,
    /// Its volume label; empty when it has none.
    pub label: String,
}

/// What an adapter tells about its system's disks.
pub trait Host: Send + Sync {
    /// Held while a call touches a place, such as Windows' disk dialogs off on the thread.
    type Quiet;

    /// Starts a touch.
    fn quiet(&self) -> Self::Quiet;

    /// The cloud folders its table names, in the order offered, with any a system finds by account.
    fn clouds(&self) -> Cow<'_, [Cloud]>;

    /// The folder environment variable `name` holds.
    fn base(&self, name: &str) -> Option<PathBuf>;

    /// The drives there now, in the order the folder list shows them.
    fn drives(&self) -> Vec<Drive>;

    /// The name `drive` shows.
    fn drive_name(&self, drive: &Drive) -> String;

    /// Whether `entry`, with the facts its folder's listing gave, shows in lists and finds; a leading dot hides it on
    /// every Unix system.
    fn shows(&self, entry: &DirEntry, facts: &Metadata) -> bool {
        let _ = facts;
        !entry.file_name().as_encoded_bytes().starts_with(b".")
    }

    /// The port error `e` becomes, by the standard library's reading of it.
    fn error(&self, e: &io::Error) -> PlaceError {
        match e.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::StaleNetworkFileHandle => {
                PlaceError::Missing
            }
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => PlaceError::Full,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => PlaceError::ReadOnly,
            _ => PlaceError::Io,
        }
    }

    /// The bytes free to us where `folder` is.
    ///
    /// # Errors
    /// The system's own, such as for a folder that is gone.
    fn free(&self, folder: &Path) -> io::Result<u64>;
}

/// `error` when a call may return it, else `Io`.
fn only(error: PlaceError, kept: &[PlaceError]) -> PlaceError {
    if kept.contains(&error) {
        error
    } else {
        PlaceError::Io
    }
}

/// Marks a touch of a place's folder or file; a test build notes whether the host's guard was held then.
fn touch() {
    #[cfg(test)]
    tests::stand::note();
}

#[cfg(test)]
mod tests;
