//! `WinHost`: what the shared places port asks of Windows, over the table, the environment, the drives Windows lists
//! and the disk room.

use super::quiet::Quiet;
use super::table::Table;
use super::{drives, hides, table};
use crate::disk::WinDiskRoom;
use kx_crypto::DiskRoom;
use kx_module_api::ports::PlaceError;
use kx_platform::places::{Cloud, DiskPlaces, Drive, Host};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::{DirEntry, Metadata};
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The places port on Windows.
pub type WinPlaces = DiskPlaces<WinHost>;

/// Lists the drives Windows has now.
type Lister = Box<dyn Fn() -> Vec<Drive> + Send + Sync>;

/// Windows' side of the places. It has no `Debug`, as its folders name the user.
pub struct WinHost {
    /// The folder each environment variable the table names holds.
    env: HashMap<String, PathBuf>,
    drives: Lister,
    room: Box<dyn DiskRoom>,
}

impl WinHost {
    /// This session's environment, Windows' drives and their free space.
    #[must_use]
    pub fn new() -> Self {
        let env = table().map(env).unwrap_or_default();
        let lister = || table().map(drives::live).unwrap_or_default();
        Self::at(env, Box::new(lister), Box::new(WinDiskRoom))
    }

    /// The host over `env`, the drives `drives` lists and `room`, as tests build it.
    pub(super) fn at(
        env: HashMap<String, PathBuf>,
        drives: Lister,
        room: Box<dyn DiskRoom>,
    ) -> Self {
        Self { env, drives, room }
    }
}

impl Default for WinHost {
    fn default() -> Self {
        Self::new()
    }
}

/// The folder each environment variable `table` names holds, when it holds one.
fn env(table: &Table) -> HashMap<String, PathBuf> {
    let names = table.cloud.iter().filter_map(|c| c.env.clone());
    let held = |name: String| {
        let value = std::env::var_os(&name).filter(|v| !v.is_empty());
        value.map(|v| (name, PathBuf::from(v)))
    };
    names.filter_map(held).collect()
}

impl Host for WinHost {
    type Quiet = Quiet;

    fn quiet(&self) -> Quiet {
        Quiet::new()
    }

    fn clouds(&self) -> Cow<'_, [Cloud]> {
        Cow::Borrowed(table().map_or(&[], |t| &t.cloud))
    }

    fn base(&self, name: &str) -> Option<PathBuf> {
        self.env.get(name).cloned()
    }

    fn drives(&self) -> Vec<Drive> {
        (self.drives)()
    }

    fn drive_name(&self, drive: &Drive) -> String {
        table().map_or_else(String::new, |t| t.drive_name(&drive.root, &drive.label))
    }

    fn shows(&self, _entry: &DirEntry, facts: &Metadata) -> bool {
        !hides(facts.file_attributes())
    }

    fn error(&self, e: &io::Error) -> PlaceError {
        table().map_or(PlaceError::Io, |t| t.error(e))
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        self.room.free(folder)
    }
}
