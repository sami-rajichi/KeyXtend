//! `LinuxHost`: what the shared places port asks of Linux, over the environment, the mounts and the disk room.

use super::SHIPPED;
use crate::disk::LinuxDiskRoom;
use crate::mounts::Mounts;
use kx_crypto::DiskRoom;
use kx_platform::places::{Cloud, DiskPlaces, Drive, Host};
use std::borrow::Cow;
use std::env;
use std::io;
use std::path::{Path, PathBuf};

/// The places port on Linux.
pub type LinuxPlaces = DiskPlaces<LinuxHost>;

/// Linux's side of the places: this session's environment and the mounts of each ask.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxHost;

impl Host for LinuxHost {
    /// No dialog of the system's ever opens over a touch here.
    type Quiet = ();

    fn quiet(&self) {}

    fn clouds(&self) -> Cow<'_, [Cloud]> {
        Cow::Borrowed(SHIPPED.as_ref().map_or(&[], |t| &t.cloud))
    }

    fn base(&self, name: &str) -> Option<PathBuf> {
        let held = env::var_os(name).map(PathBuf::from);
        held.filter(|folder| folder.is_absolute())
    }

    fn drives(&self) -> Vec<Drive> {
        let Some(table) = SHIPPED.as_ref() else {
            return Vec::new();
        };
        // Without the kernel's list, only the home folder and the root are known.
        let mounts = Mounts::now().unwrap_or_default();
        table.drives(self.base(&table.home).as_deref(), &mounts)
    }

    fn drive_name(&self, drive: &Drive) -> String {
        drive.label.clone()
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        LinuxDiskRoom.free(folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::{BOX_MARK, PlaceKind, PlaceState, Places, box_file};
    use kx_test_support::tempdir::TempDir;

    #[test]
    fn this_computer_s_list_ends_at_the_root_and_starts_at_home() {
        let drives = LinuxHost.drives();
        let last = drives.last().unwrap();
        assert!(last.root == Path::new("/") && last.kind == PlaceKind::Drive);
        if let Some(home) = LinuxHost.base("HOME") {
            assert_eq!(drives[0].root, home);
        }
    }

    #[test]
    fn a_box_is_written_and_read_back_on_a_real_disk() {
        let dir = TempDir::new("linux-places").unwrap();
        let folder = dir.path().join("sync");
        std::fs::create_dir(&folder).unwrap();
        let places = LinuxPlaces::new(LinuxHost, dir.path().join("data"));
        assert_eq!(places.state(&folder, 1), PlaceState::Ready);
        assert_eq!(places.write(&folder, &BOX_MARK), Ok(()));
        let read = places.read(&folder.join(box_file()), 1 << 10).unwrap();
        assert_eq!(read.expose(), &BOX_MARK);
    }
}
