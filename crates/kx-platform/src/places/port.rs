//! `DiskPlaces`: the places port over an adapter's `Host` and the file system.

use super::{Cloud, Drive, Host, Rules, file, list, paths};
use kx_module_api::Redacted;
use kx_module_api::ports::{Found, Place, PlaceError, PlaceKind, PlaceState, Places};
use std::cmp::Reverse;
use std::path::{Path, PathBuf};

/// The places port of `H`'s system. It has no `Debug`, as its folders name the user.
pub struct DiskPlaces<H> {
    host: H,
    /// The data folder, which no box may go in, above or below.
    data: PathBuf,
}

impl<H: Host> DiskPlaces<H> {
    /// The places `host` tells; the data folder `data` is refused as one.
    #[must_use]
    pub fn new(host: H, data: PathBuf) -> Self {
        Self { host, data }
    }

    /// The drives there now, in the host's order; those served from elsewhere only when `remote`.
    fn drives(&self, remote: bool) -> Vec<Drive> {
        let listed = self.host.drives().into_iter();
        let listed = listed.filter(|d| remote || !d.remote);
        listed.filter(|d| d.root.is_dir()).collect()
    }

    /// `drive` as a place.
    fn place(&self, drive: &Drive) -> Place {
        Place {
            kind: drive.kind,
            name: Redacted::new(self.host.drive_name(drive)),
            path: Redacted::new(drive.root.clone()),
        }
    }

    /// The folder `cloud` names, when its base is known and absolute.
    fn folder(&self, cloud: &Cloud, drives: &[Drive]) -> Option<PathBuf> {
        let labelled = |label: &String| drives.iter().find(|d| d.label.eq_ignore_ascii_case(label));
        let base = match (&cloud.env, &cloud.label) {
            (Some(env), _) => self.host.base(env),
            (None, Some(label)) => labelled(label).map(|d| d.root.clone()),
            (None, None) => None,
        };
        let base = base.filter(|b| b.is_absolute())?;
        Some(cloud.parts.iter().fold(base, |path, part| path.join(part)))
    }

    /// The cloud folders there now, in the table's order, each once.
    fn clouds(&self, drives: &[Drive]) -> Vec<Place> {
        let (mut seen, mut found) = (Vec::new(), Vec::new());
        for cloud in self.host.clouds().as_ref() {
            let Some(folder) = self.folder(cloud, drives).filter(|f| f.is_dir()) else {
                continue;
            };
            let key = paths::key(&folder);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let own = folder.file_name().map(|n| n.to_string_lossy().into_owned());
            let name = cloud.name.clone().or(own).unwrap_or_default();
            found.push(Place {
                kind: PlaceKind::Cloud,
                name: Redacted::new(name),
                path: Redacted::new(folder),
            });
        }
        found
    }
}

/// The length of `bytes` as the port counts it.
fn len(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

impl<H: Host> Places for DiskPlaces<H> {
    fn suggested(&self) -> Vec<Place> {
        let _quiet = self.host.quiet();
        let drives = self.drives(false);
        let mut places = self.clouds(&drives);
        let removable = drives.iter().filter(|d| d.kind == PlaceKind::Removable);
        places.extend(removable.map(|d| self.place(d)));
        places
    }

    fn folders(&self, folder: Option<&Path>) -> Result<Vec<Place>, PlaceError> {
        let _quiet = self.host.quiet();
        match folder {
            None => Ok(self.drives(true).iter().map(|d| self.place(d)).collect()),
            Some(folder) => list::folders(&self.host, folder, Rules::shipped()?),
        }
    }

    fn files(&self, folder: &Path, ext: &str) -> Result<Vec<Place>, PlaceError> {
        let _quiet = self.host.quiet();
        list::files(&self.host, folder, ext, Rules::shipped()?)
    }

    fn find(&self) -> Vec<Found> {
        let _quiet = self.host.quiet();
        let Ok(rules) = Rules::shipped() else {
            return Vec::new();
        };
        let places = self.suggested();
        let each = places
            .iter()
            .flat_map(|p| list::boxes(&self.host, p, rules));
        let mut found: Vec<Found> = each.collect();
        found.sort_by_key(|f| Reverse(f.modified_ms));
        found
    }

    fn modified(&self, file: &Path) -> Option<i64> {
        let _quiet = self.host.quiet();
        file::modified(file)
    }

    fn read(&self, file: &Path, cap: u64) -> Result<Redacted<Vec<u8>>, PlaceError> {
        let _quiet = self.host.quiet();
        file::read(&self.host, file, cap).map(Redacted::new)
    }

    fn write(&self, folder: &Path, bytes: &[u8]) -> Result<(), PlaceError> {
        let _quiet = self.host.quiet();
        let rules = Rules::shipped()?;
        if paths::touches(folder, &self.data) {
            return Err(PlaceError::Refused);
        }
        if !folder.is_dir() {
            return Err(PlaceError::Missing);
        }
        if self.host.free(folder).is_ok_and(|free| free < len(bytes)) {
            return Err(PlaceError::Full);
        }
        file::write(folder, bytes, rules).map_err(|e| self.host.error(&e))
    }

    fn state(&self, folder: &Path, need: u64) -> PlaceState {
        let _quiet = self.host.quiet();
        if paths::touches(folder, &self.data) {
            return PlaceState::Refused;
        }
        if !folder.is_dir() {
            return PlaceState::Missing;
        }
        match self.host.free(folder) {
            Ok(free) if free < need => PlaceState::Full,
            Ok(_) => PlaceState::Ready,
            Err(_) => PlaceState::Missing,
        }
    }
}
