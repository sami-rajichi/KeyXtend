//! The backup box's places on macOS (P15, ADR-0038 decision 7), under the port every system shares
//! (`kx_platform::places`): the home folder, the disks in `/Volumes`, and the cloud folders `places.toml` names, each
//! cloud app's account folders included. The rules are pure and tested everywhere; no path is ever logged or printed.

#[cfg(target_os = "macos")]
mod host;

#[cfg(target_os = "macos")]
pub use host::{MacHost, MacPlaces};

use kx_module_api::ports::PlaceKind;
use kx_platform::places::{Cloud, Drive, one_name};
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
    volumes: PathBuf,
    cloud: Vec<Cloud>,
    accounts: Accounts,
}

/// Where the cloud apps keep a folder per account, and how each app's are read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Accounts {
    parts: Vec<String>,
    app: Vec<App>,
}

/// One cloud app's account folders.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct App {
    start: String,
    name: String,
    #[serde(default)]
    inside: Vec<String>,
}

/// One entry of `/Volumes`, as the disk calls tell it. It has no `Debug`, as a name may tell the user's.
#[derive(Clone)]
struct Disk {
    /// Its folder there.
    at: PathBuf,
    /// What it is.
    kind: Kind,
}

/// What an entry of `/Volumes` is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Kind {
    /// The link to the main disk, which bears its name.
    Main,
    /// A disk the user can pull out, and write to.
    Stick,
    /// Any other disk of this Mac's.
    Fixed,
    /// A disk another machine serves.
    Away,
}

impl Table {
    /// The folders the accounts lie in, below the home folder `home`.
    fn storage(&self, home: &Path) -> PathBuf {
        let parts = self.accounts.parts.iter();
        parts.fold(home.to_path_buf(), |path, part| path.join(part))
    }

    /// The table's cloud folders, then one for each of the account folders named in `accounts`, in the apps' order.
    fn clouds(&self, accounts: &[String]) -> Vec<Cloud> {
        let mut all = self.cloud.clone();
        for app in &self.accounts.app {
            let own = |name: &&String| name.starts_with(&app.start) && one_name(name);
            for name in accounts.iter().filter(own) {
                all.extend(self.account(app, name));
            }
        }
        all
    }

    /// The folders that may take files in `app`'s account folder `name`.
    fn account(&self, app: &App, name: &str) -> Vec<Cloud> {
        let mut top = self.accounts.parts.clone();
        top.push(name.to_owned());
        let cloud = |parts| Cloud {
            name: Some(app.name.clone()),
            env: Some(self.home.clone()),
            label: None,
            parts,
        };
        if app.inside.is_empty() {
            return vec![cloud(top)];
        }
        let inside = |folder: &String| [top.as_slice(), std::slice::from_ref(folder)].concat();
        app.inside.iter().map(|f| cloud(inside(f))).collect()
    }

    /// The drives that lead the folder list: the home folder, the sticks, the other disks, then the main one.
    fn drives(&self, home: Option<&Path>, disks: &[Disk]) -> Vec<Drive> {
        let of = |kinds: &[Kind], shown| -> Vec<Drive> {
            let found = disks.iter().filter(|d| kinds.contains(&d.kind));
            found
                .map(|d| drive(shown, d.kind == Kind::Away, &d.at, &d.at))
                .collect()
        };
        let home = home.map(|h| drive(PlaceKind::Folder, false, h, h));
        let mut all: Vec<Drive> = home.into_iter().collect();
        all.extend(of(&[Kind::Stick], PlaceKind::Removable));
        all.extend(of(&[Kind::Fixed, Kind::Away], PlaceKind::Drive));
        let main = disks.iter().find(|d| d.kind == Kind::Main);
        let named = main.map_or(&self.root, |d| &d.at);
        all.push(drive(PlaceKind::Drive, false, &self.root, named));
        all
    }
}

/// The drive at `root`, labelled by the name of the folder `named`, as Finder shows it.
fn drive(kind: PlaceKind, remote: bool, root: &Path, named: &Path) -> Drive {
    let name = named.file_name().unwrap_or(named.as_os_str());
    Drive {
        kind,
        remote,
        root: root.to_path_buf(),
        label: name.to_string_lossy().into_owned(),
    }
}

#[cfg(test)]
mod tests;
