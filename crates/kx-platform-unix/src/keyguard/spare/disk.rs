//! The spare on disk: its folder opens through a checked handle, and its file opens relative to that, never through a
//! link. A new spare is written whole to a draft, then linked to its name, so a stop never leaves half a key.

use super::{Spare, alone};
use crate::folder;
use crate::keyguard::{Fault, WrapKey, new_wrap_key, wrap_key};
use kx_crypto::{KEY_LEN, Zeroizing};
use kx_platform::GUARD_DIR;
use rustix::fs::{AtFlags, fsync, linkat};
use rustix::io::Errno;
use rustix::process::geteuid;
use std::fs::DirBuilder;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};

impl Spare {
    /// The spare's key, or `None` when there is none yet; it never makes one.
    ///
    /// # Errors
    /// `Other` for a folder or file that is not this user's alone, a link, or a file that holds no key.
    pub fn read(&self) -> Result<Option<WrapKey>, Fault> {
        match folder::check_in(&self.data, GUARD_DIR, self.table.dir_mode) {
            Ok(dir) => self.read_in(&dir),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(Fault::Other),
        }
    }

    /// The spare's key, or a new one, written whole first; an existing spare is never replaced.
    ///
    /// # Errors
    /// `Other` as `read` says, or when a folder or the file cannot be made.
    pub fn kept_or_made(&self) -> Result<WrapKey, Fault> {
        DirBuilder::new()
            .recursive(true)
            .mode(self.table.dir_mode)
            .create(&self.data)
            .map_err(|_| Fault::Other)?;
        let dir = folder::make_in(&self.data, GUARD_DIR, self.table.dir_mode)
            .map_err(|_| Fault::Other)?;
        match self.read_in(&dir)? {
            Some(key) => Ok(key),
            None => self.made_in(&dir),
        }
    }

    /// The key in the spare's file in `dir`, checked through its handle.
    fn read_in(&self, dir: &OwnedFd) -> Result<Option<WrapKey>, Fault> {
        let mut file = match folder::read(dir, &self.table.file) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Fault::Other),
        };
        let is = file.metadata().map_err(|_| Fault::Other)?;
        let me = geteuid().as_raw();
        if !alone(
            is.is_file(),
            is.mode(),
            is.uid(),
            me,
            self.table.file_mode,
            is.len(),
        ) {
            return Err(Fault::Other);
        }
        let mut bytes = Zeroizing::new([0; KEY_LEN]);
        file.read_exact(&mut bytes[..]).map_err(|_| Fault::Other)?;
        wrap_key(&bytes[..]).map(Some).ok_or(Fault::Other)
    }

    /// A new key, written to a fresh draft, linked to the spare's name and kept on disk before it is used.
    fn made_in(&self, dir: &OwnedFd) -> Result<WrapKey, Fault> {
        let key = new_wrap_key()?;
        let (file, draft) = (&self.table.file, &self.table.draft);
        let _ = folder::remove(dir, draft);
        let written = folder::create(dir, draft, self.table.file_mode, true)
            .and_then(|mut f| f.write_all(&key[..]).and_then(|()| f.sync_all()));
        let linked = written
            .map_err(|_| Errno::IO)
            .and_then(|()| linkat(dir, draft, dir, file, AtFlags::empty()));
        let _ = folder::remove(dir, draft);
        match linked {
            Ok(()) => fsync(dir).map(|()| key).map_err(|_| Fault::Other),
            Err(Errno::EXIST) => self.read_in(dir)?.ok_or(Fault::Other),
            Err(_) => Err(Fault::Other),
        }
    }
}

#[cfg(test)]
mod tests;
