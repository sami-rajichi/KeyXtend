//! `MacHost`: what the shared places port asks of macOS, over the environment, `/Volumes` and `statfs`.

use super::{Disk, Kind, SHIPPED, Table};
use crate::volumes::{Disks, MacDiskRoom};
use kx_crypto::DiskRoom;
use kx_platform::places::{Cloud, DiskPlaces, Drive, Host};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSNumber, NSString, NSURL, NSURLVolumeIsInternalKey};
use std::borrow::Cow;
use std::env;
use std::fs::{self, DirEntry, Metadata};
use std::io;
use std::os::macos::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The places port on macOS.
pub type MacPlaces = DiskPlaces<MacHost>;

/// macOS's side of the places: this session's environment and the disks of each ask.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacHost;

impl Host for MacHost {
    /// macOS asks once, over a first touch, whether we may read a cloud's or a stick's folder; nothing can keep it off.
    type Quiet = ();

    fn quiet(&self) {}

    fn clouds(&self) -> Cow<'_, [Cloud]> {
        let Some(table) = SHIPPED.as_ref() else {
            return Cow::Borrowed(&[]);
        };
        let home = self.base(&table.home);
        let accounts = home.map(|h| names(&table.storage(&h)));
        Cow::Owned(table.clouds(&accounts.unwrap_or_default()))
    }

    fn base(&self, name: &str) -> Option<PathBuf> {
        let held = env::var_os(name).map(PathBuf::from);
        held.filter(|folder| folder.is_absolute())
    }

    fn drives(&self) -> Vec<Drive> {
        let Some(table) = SHIPPED.as_ref() else {
            return Vec::new();
        };
        table.drives(self.base(&table.home).as_deref(), &disks(table))
    }

    fn drive_name(&self, drive: &Drive) -> String {
        drive.label.clone()
    }

    /// A leading dot hides an entry, as does Finder's own mark, which the user's `Library` bears.
    fn shows(&self, entry: &DirEntry, facts: &Metadata) -> bool {
        let dot = entry.file_name().as_encoded_bytes().starts_with(b".");
        !dot && facts.st_flags() & libc::UF_HIDDEN == 0
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        MacDiskRoom.free(folder)
    }
}

/// The names in `folder` that are text, by name, as one order for every ask.
fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort_unstable();
    names
}

/// Every disk Finder shows in `/Volumes`, by name.
fn disks(table: &Table) -> Vec<Disk> {
    let used = Disks::now();
    let each = names(&table.volumes).into_iter();
    each.map(|n| table.volumes.join(n))
        .filter_map(|at| {
            let kind = kind(table, used.as_ref(), &at)?;
            Some(Disk { at, kind })
        })
        .collect()
}

/// What the entry `at` of `/Volumes` is; none for one Finder hides, or a plain folder left behind by a disk that went.
/// The disks in `used` are asked first, as a touch of a lost network disk may never come back.
fn kind(table: &Table, used: Option<&Disks>, at: &Path) -> Option<Kind> {
    let Some(disk) = used.and_then(|all| all.at(at)) else {
        let main = fs::read_link(at).is_ok_and(|to| to == table.root);
        return main.then_some(Kind::Main);
    };
    if disk.unseen() {
        return None;
    }
    Some(if disk.away() {
        Kind::Away
    } else if disk.sealed() || internal(at) {
        Kind::Fixed
    } else {
        Kind::Stick
    })
}

/// Whether the disk at `at` is built into this Mac.
fn internal(at: &Path) -> bool {
    let Some(path) = at.to_str() else {
        return false;
    };
    let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(path), true);
    let mut value: Option<Retained<AnyObject>> = None;
    #[allow(unsafe_code, reason = "The key is the system's own constant.")]
    // SAFETY: the out value is a live local, and any object it gets is checked before use.
    let read = unsafe { url.getResourceValue_forKey_error(&mut value, NSURLVolumeIsInternalKey) };
    let number = value.and_then(|v| v.downcast::<NSNumber>().ok());
    read.is_ok() && number.is_some_and(|n| n.as_bool())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::{BOX_MARK, PlaceKind, PlaceState, Places, box_file};
    use kx_test_support::tempdir::TempDir;

    #[test]
    fn this_mac_s_list_starts_at_home_and_ends_at_the_main_disk_by_its_name() {
        let drives = MacHost.drives();
        let last = drives.last().unwrap();
        assert!(last.root == Path::new("/") && last.kind == PlaceKind::Drive);
        assert_ne!(last.label, "/", "the link in /Volumes names it");
        if let Some(home) = MacHost.base("HOME") {
            assert_eq!(drives[0].root, home);
        }
    }

    #[test]
    fn the_library_folder_is_hidden_as_in_finder() {
        let home = MacHost.base("HOME").unwrap();
        let shown = |name: &str| {
            let entry = fs::read_dir(&home).unwrap().flatten();
            let entry = entry.into_iter().find(|e| e.file_name() == name).unwrap();
            MacHost.shows(&entry, &entry.metadata().unwrap())
        };
        assert!(!shown("Library"));
        assert!(shown("Documents"));
    }

    #[test]
    fn a_box_is_written_and_read_back_on_a_real_disk() {
        let dir = TempDir::new("mac-places").unwrap();
        let folder = dir.path().join("sync");
        fs::create_dir(&folder).unwrap();
        let places = MacPlaces::new(MacHost, dir.path().join("data"));
        assert_eq!(places.state(&folder, 1), PlaceState::Ready);
        assert_eq!(places.write(&folder, &BOX_MARK), Ok(()));
        let read = places.read(&folder.join(box_file()), 1 << 10).unwrap();
        assert_eq!(read.expose(), &BOX_MARK);
    }
}
