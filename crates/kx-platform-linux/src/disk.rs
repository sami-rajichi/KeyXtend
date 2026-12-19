//! The shelf's drive on Linux (P15): the bytes free to us through `statvfs`, and as its name the mount point that holds
//! the folder (`mounts`).

use crate::mounts::Mounts;
use kx_crypto::DiskRoom;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// The Linux disk room: free bytes as an ordinary user may use them, and the mount point that holds a folder.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxDiskRoom;

impl DiskRoom for LinuxDiskRoom {
    fn free(&self, path: &Path) -> io::Result<u64> {
        let room = rustix::fs::statvfs(path)?;
        Ok(room.f_bavail.saturating_mul(room.f_frsize))
    }

    fn drive(&self, path: &Path) -> io::Result<String> {
        let mounts = Mounts::now().ok_or(ErrorKind::InvalidData)?;
        let real = fs::canonicalize(path)?;
        let mount = mounts.holding(&real).ok_or(ErrorKind::NotFound)?;
        Ok(String::from_utf8_lossy(&mount.point).into_owned())
    }
}

#[cfg(test)]
mod tests;
