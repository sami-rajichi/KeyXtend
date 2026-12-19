//! The disks in use on macOS (P15), by `statfs` alone, which asks no permission: where each is mounted, its free bytes,
//! and whether another machine serves it.

use kx_crypto::DiskRoom;
use rustix::fs::{StatFs, statfs};
use std::ffi::{OsStr, c_int};
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

/// Room for disks that come between two asks.
const SPARE: usize = 8;

/// The disk that holds a folder, as `statfs` tells it. It has no `Debug`, as a folder may name the user.
pub(crate) struct Volume(StatFs);

impl Volume {
    /// The disk that holds `path`.
    pub(crate) fn of(path: &Path) -> io::Result<Self> {
        Ok(Self(statfs(path)?))
    }

    /// Whether mount flag `flag` is set.
    fn has(&self, flag: c_int) -> bool {
        self.0.f_flags & flag.cast_unsigned() != 0
    }

    /// Whether another machine serves it.
    pub(crate) fn away(&self) -> bool {
        !self.has(libc::MNT_LOCAL)
    }

    /// Whether Finder keeps it out of sight, such as Time Machine's own.
    pub(crate) fn unseen(&self) -> bool {
        self.has(libc::MNT_DONTBROWSE)
    }

    /// Whether nothing can be written there, as on an installer's image.
    pub(crate) fn sealed(&self) -> bool {
        self.has(libc::MNT_RDONLY)
    }

    /// The bytes free to an ordinary user.
    fn free(&self) -> u64 {
        self.0.f_bavail.saturating_mul(u64::from(self.0.f_bsize))
    }

    /// The folder it is mounted on.
    pub(crate) fn point(&self) -> PathBuf {
        let name = self.0.f_mntonname.iter().map(|c| c.cast_unsigned());
        let name: Vec<u8> = name.take_while(|b| *b != 0).collect();
        PathBuf::from(OsStr::from_bytes(&name))
    }
}

/// Every disk in use, from the system's own list, which touches none of them, so a lost network disk cannot hold us.
pub(crate) struct Disks(Vec<Volume>);

impl Disks {
    /// The disks now; `None` when the system does not list them.
    pub(crate) fn now() -> Option<Self> {
        let room = list(&mut [])?.checked_add(SPARE)?;
        let mut all = Vec::with_capacity(room);
        let got = list(all.spare_capacity_mut())?;
        #[allow(unsafe_code, reason = "The system filled the first `got` records.")]
        // SAFETY: `list` gives no more than the room it had, and the system wrote each record whole.
        unsafe {
            all.set_len(got);
        }
        Some(Self(all.into_iter().map(Volume).collect()))
    }

    /// The disk mounted on `folder` itself.
    pub(crate) fn at(&self, folder: &Path) -> Option<&Volume> {
        self.0.iter().find(|d| d.point() == folder)
    }

    /// Whether another machine serves the disk that holds absolute path `path`; one on no known disk counts as away.
    pub(crate) fn away(&self, path: &Path) -> bool {
        let over = self.0.iter().filter(|d| path.starts_with(d.point()));
        let nearest = over.max_by_key(|d| d.point().as_os_str().len());
        nearest.is_none_or(Volume::away)
    }
}

/// Lists the disks into `room`, as many as fit, and gives how many; without room, how many there are.
fn list(room: &mut [MaybeUninit<StatFs>]) -> Option<usize> {
    let bytes = c_int::try_from(size_of_val(room)).ok()?;
    let into = if room.is_empty() {
        null_mut()
    } else {
        room.as_mut_ptr().cast()
    };
    #[allow(unsafe_code, reason = "The list has no safe call.")]
    // SAFETY: `into` is null, or room for `bytes` bytes of records of the system's own shape.
    let got = unsafe { libc::getfsstat(into, bytes, libc::MNT_NOWAIT) };
    let got = usize::try_from(got).ok()?;
    (room.is_empty() || got <= room.len()).then_some(got)
}

/// The macOS disk room: the bytes an ordinary user may use, and the mount point that holds a folder.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacDiskRoom;

impl DiskRoom for MacDiskRoom {
    fn free(&self, path: &Path) -> io::Result<u64> {
        Volume::of(path).map(|v| v.free())
    }

    fn drive(&self, path: &Path) -> io::Result<String> {
        Volume::of(path).map(|v| v.point().to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_test_support::tempdir::TempDir;

    #[test]
    fn a_folder_has_free_bytes_on_a_disk_of_this_mac() {
        let dir = TempDir::new("disk-free").unwrap();
        assert!(MacDiskRoom.free(dir.path()).unwrap() > 0);
        let disk = Volume::of(dir.path()).unwrap();
        assert!(!disk.away() && !disk.sealed());
    }

    #[test]
    fn a_folder_names_the_mount_point_it_sits_under() {
        assert_eq!(MacDiskRoom.drive(Path::new("/")).unwrap(), "/");
        let dir = TempDir::new("disk-name").unwrap();
        let drive = MacDiskRoom.drive(dir.path()).unwrap();
        assert!(Path::new(&drive).is_absolute(), "{drive}");
    }

    #[test]
    fn the_list_of_disks_holds_this_mac_s_own_and_none_is_away() {
        let dir = TempDir::new("disk-list").unwrap();
        let disks = Disks::now().unwrap();
        assert!(!disks.away(dir.path()) && !disks.away(Path::new("/")));
        assert!(disks.away(Path::new("no/disk")), "a path on no disk");
    }

    #[test]
    fn a_disk_is_found_by_the_folder_it_is_mounted_on_alone() {
        let dir = TempDir::new("disk-at").unwrap();
        let disks = Disks::now().unwrap();
        assert!(disks.at(Path::new("/")).is_some_and(|d| !d.away()));
        assert!(disks.at(dir.path()).is_none(), "a plain folder");
    }

    #[test]
    fn a_missing_folder_reads_as_an_error() {
        let dir = TempDir::new("disk-gone").unwrap();
        let gone = dir.path().join("gone");
        assert!(MacDiskRoom.free(&gone).is_err());
        assert!(MacDiskRoom.drive(&gone).is_err());
    }
}
