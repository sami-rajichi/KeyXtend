//! The models host's disk on Linux: the home folder and the local disks mounted by hand (`places::local`), a folder's
//! free bytes, a file's SHA-256 read in pieces and never through a link, dot names hidden, and a models folder only its
//! owner may enter.

use super::TABLE;
use crate::disk::LinuxDiskRoom;
use crate::places::{LinuxHost, local};
use kx_crypto::DiskRoom;
use kx_module_api::Redacted;
use kx_module_api::ports::{Drive, Fingerprint, MAX_SOUND_BYTES};
use kx_platform::models::Disk;
use kx_platform::places::Host;
use rustix::fs::OFlags;
use sha2::{Digest, Sha256};
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

/// Bytes read at a time: the frames' piece size, a buffer the process already budgets for.
const PIECE: usize = MAX_SOUND_BYTES;

/// The Linux disk the models host reads and makes folders on.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxDisk;

impl Disk for LinuxDisk {
    fn drives(&self) -> Vec<Drive> {
        let room = |d: kx_platform::places::Drive| {
            let free = LinuxDiskRoom.free(&d.root).ok()?;
            let (root, name) = (Redacted::new(d.root), Redacted::new(d.label));
            Some(Drive { root, name, free })
        };
        local(LinuxHost.drives())
            .into_iter()
            .filter_map(room)
            .collect()
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        LinuxDiskRoom.free(folder)
    }

    fn sha256(&self, file: &Path) -> io::Result<[u8; Fingerprint::BYTES]> {
        let (mut file, size) = open(file)?;
        let (mut hash, mut piece, mut read) = (Sha256::new(), vec![0; PIECE], 0_u64);
        loop {
            let got = file.read(&mut piece)?;
            let Some(part) = piece.get(..got).filter(|p| !p.is_empty()) else {
                break;
            };
            hash.update(part);
            read += u64::try_from(got).unwrap_or(u64::MAX);
        }
        if read != size || file.metadata()?.len() != size {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(hash.finalize().into())
    }

    fn hidden(&self, path: &Path) -> bool {
        let Some(t) = TABLE.as_ref() else {
            return false;
        };
        path.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(&t.models.hidden))
    }

    fn make_guarded(&self, folder: &Path) -> io::Result<()> {
        let t = TABLE.as_ref().ok_or(ErrorKind::Unsupported)?;
        DirBuilder::new().mode(t.models.mode).create(folder)
    }
}

/// `path` opened to read, never through a link nor waiting on a pipe, with its size; `InvalidInput` for anything but a
/// file.
fn open(path: &Path) -> io::Result<(File, u64)> {
    let flags = (OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed();
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(flags)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    Ok((file, meta.len()))
}
