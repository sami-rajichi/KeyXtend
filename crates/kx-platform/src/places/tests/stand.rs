//! A stand-in host over a temp tree: its clouds, its drives and its free space are the test's, and it notes whether
//! each touch of a place came while its guard was held.

use super::super::{Cloud, DiskPlaces, Drive, Host};
use crate::APP_DIR_NAME;
use kx_module_api::ports::{BOX_MARK, BOX_VERSION, PlaceKind};
use kx_test_support::tempdir::TempDir;
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::time::{Duration, UNIX_EPOCH};

thread_local! {
    /// How many guards this thread holds.
    static HELD: Cell<u32> = const { Cell::new(0) };
    /// Whether this thread's last touch came under one; `None` before any.
    static NOTED: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Notes a touch of a place.
pub(in crate::places) fn note() {
    NOTED.set(Some(HELD.get() > 0));
}

/// Whether the last touch came under a guard, forgetting it.
pub(super) fn noted() -> Option<bool> {
    NOTED.take()
}

/// The stand-in's guard.
pub(super) struct Held;

impl Drop for Held {
    fn drop(&mut self) {
        HELD.set(HELD.get() - 1);
    }
}

/// The stand-in host.
#[derive(Default)]
pub(super) struct StandHost {
    env: HashMap<String, PathBuf>,
    clouds: Vec<Cloud>,
    drives: Vec<Drive>,
    free: Arc<AtomicU64>,
}

impl Host for StandHost {
    type Quiet = Held;

    fn quiet(&self) -> Held {
        HELD.set(HELD.get() + 1);
        Held
    }

    fn clouds(&self) -> Cow<'_, [Cloud]> {
        Cow::Borrowed(&self.clouds)
    }

    fn base(&self, name: &str) -> Option<PathBuf> {
        self.env.get(name).cloned()
    }

    fn drives(&self) -> Vec<Drive> {
        note();
        self.drives.clone()
    }

    fn drive_name(&self, drive: &Drive) -> String {
        drive.label.clone()
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        note();
        fs::metadata(folder).map(|_| self.free.load(SeqCst))
    }
}

/// A temp tree with a data folder, and the host over it.
pub(super) struct Stand {
    dir: TempDir,
    pub(super) top: PathBuf,
    host: StandHost,
}

impl Stand {
    /// A fresh tree named after `label`, with a roomy disk.
    pub(super) fn new(label: &str) -> Self {
        let dir = TempDir::new(label).unwrap();
        let top = dir.path().to_path_buf();
        let host = StandHost::default();
        host.free.store(u64::MAX, SeqCst);
        let stand = Self { dir, top, host };
        stand.make(&format!("data/{APP_DIR_NAME}"));
        stand
    }

    /// The data folder.
    pub(super) fn data(&self) -> PathBuf {
        self.top.join("data").join(APP_DIR_NAME)
    }

    /// Makes the folder `rel` in the tree.
    pub(super) fn make(&self, rel: &str) -> PathBuf {
        let folder = self.top.join(rel);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Sets the variable `name` to `folder`.
    pub(super) fn set_env(&mut self, name: &str, folder: &Path) {
        self.host.env.insert(name.into(), folder.to_path_buf());
    }

    /// Adds the cloud row `row`.
    pub(super) fn add_cloud(&mut self, row: &str) {
        let cloud: Cloud = toml::from_str(row).unwrap();
        assert!(cloud.valid(), "{row}");
        self.host.clouds.push(cloud);
    }

    /// Adds a drive whose root is the folder `rel`, made, labelled by it.
    pub(super) fn add_drive(&mut self, kind: PlaceKind, rel: &str, remote: bool) -> PathBuf {
        let root = self.make(rel);
        self.host.drives.push(Drive {
            kind,
            remote,
            root: root.clone(),
            label: rel.into(),
        });
        root
    }

    /// The port over the tree, and its free bytes to set.
    pub(super) fn places(self) -> (DiskPlaces<StandHost>, Tree) {
        let free = self.host.free.clone();
        let data = self.data();
        let tree = Tree {
            _dir: self.dir,
            free,
        };
        (DiskPlaces::new(self.host, data), tree)
    }
}

/// What keeps a stand's tree once its port took the host.
pub(super) struct Tree {
    _dir: TempDir,
    free: Arc<AtomicU64>,
}

impl Tree {
    /// Leaves `bytes` free.
    pub(super) fn set_free(&self, bytes: u64) {
        self.free.store(bytes, SeqCst);
    }
}

/// A box's bytes: its mark and version, then `tail`.
pub(super) fn boxed(tail: &[u8]) -> Vec<u8> {
    [&BOX_MARK[..], &[BOX_VERSION], tail].concat()
}

/// Writes `bytes` as `file`, last written `secs` after the Unix epoch.
pub(super) fn plant(file: &Path, bytes: &[u8], secs: u64) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
    let open = OpenOptions::new().write(true).open(file).unwrap();
    open.set_modified(UNIX_EPOCH + Duration::from_secs(secs))
        .unwrap();
}

/// The names in `dir`, sorted.
pub(super) fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name());
    let mut names: Vec<_> = entries.map(|n| n.to_string_lossy().into_owned()).collect();
    names.sort();
    names
}
