//! The disks in use on macOS (P15), by `statfs` alone, which asks no permission: where each is mounted, its free bytes,
//! and whether another machine serves it.

use kx_crypto::DiskRoom;
use rustix::fs::{StatFs, fstatfs, statfs};
use std::ffi::{OsStr, c_int};
use std::io;
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// The disk that holds a folder, as `statfs` tells it. It has no `Debug`, as a folder may name the user.
pub(crate) struct Volume(StatFs);

impl Volume {
    /// The disk that holds `path`.
    pub(crate) fn of(path: &Path) -> io::Result<Self> {
        Ok(Self(statfs(path)?))
    }

    /// The disk that holds the open `file`.
    pub(crate) fn held(file: impl AsFd) -> io::Result<Self> {
        Ok(Self(fstatfs(file)?))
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
    fn a_missing_folder_reads_as_an_error() {
        let dir = TempDir::new("disk-gone").unwrap();
        let gone = dir.path().join("gone");
        assert!(MacDiskRoom.free(&gone).is_err());
        assert!(MacDiskRoom.drive(&gone).is_err());
    }
}
