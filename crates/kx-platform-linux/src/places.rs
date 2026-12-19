//! The backup box's places on Linux (P15, ADR-0038 decision 7), under the port every system shares
//! (`kx_platform::places`): the home folder, the sticks and disks in the kernel's list of mounts (`mounts`), and the
//! cloud folders `places.toml` names. The rules are pure and tested everywhere; no path is ever logged or printed.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only Linux lists its mounts; tests cover the rules everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod host;

#[cfg(target_os = "linux")]
pub use host::{LinuxHost, LinuxPlaces};

use crate::mounts::{Mount, Mounts};
use kx_module_api::ports::PlaceKind;
use kx_platform::places::{Cloud, Drive};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("places.toml");

/// The shipped table; a test proves it reads, and without it no place is known.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// Where the home folder, the disks and the cloud folders are.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    home: String,
    root: PathBuf,
    removable: Vec<String>,
    fixed: Vec<String>,
    cloud: Vec<Cloud>,
}

impl Table {
    /// The drives that lead the folder list: the home folder, the sticks, the other disks, then the root.
    fn drives(&self, home: Option<&Path>, mounts: &Mounts) -> Vec<Drive> {
        let below = |parents: &[String], kind| -> Vec<Drive> {
            let found = parents.iter().flat_map(|p| mounts.below(p));
            found.filter_map(|m| disk(m, kind)).collect()
        };
        let home = home.map(|h| drive(PlaceKind::Folder, mounts.away(h), h));
        let mut all: Vec<Drive> = home.into_iter().collect();
        all.extend(below(&self.removable, PlaceKind::Removable));
        all.extend(below(&self.fixed, PlaceKind::Drive));
        all.push(drive(PlaceKind::Drive, false, &self.root));
        all
    }
}

/// The home folder and the local disks mounted by hand among `drives`, where large files such as models may go; never a
/// stick, a share or the root.
pub(crate) fn local(drives: Vec<Drive>) -> Vec<Drive> {
    let root = SHIPPED.as_ref().map(|t| t.root.as_path());
    let keep =
        |d: &Drive| !d.remote && d.kind != PlaceKind::Removable && Some(d.root.as_path()) != root;
    drives.into_iter().filter(keep).collect()
}

/// The disk mounted as `mount`; none for a name that is no text, which no list could show.
fn disk(mount: &Mount, kind: PlaceKind) -> Option<Drive> {
    let point = std::str::from_utf8(&mount.point).ok()?;
    Some(drive(kind, mount.away, Path::new(point)))
}

/// The drive at `root`, labelled by its folder's own name, as file managers show a stick.
fn drive(kind: PlaceKind, remote: bool, root: &Path) -> Drive {
    let name = root.file_name().unwrap_or(root.as_os_str());
    Drive {
        kind,
        remote,
        root: root.to_path_buf(),
        label: name.to_string_lossy().into_owned(),
    }
}

#[cfg(test)]
mod tests;
