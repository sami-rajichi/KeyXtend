//! The portal's restore token in the data folder (P15, ADR-0075): read once at start, then replaced by the one the portal
//! gives back, as each token is single use. The folder must be ours with no one else able to write in it and the file
//! ours alone, and neither is opened through a link; the token never reaches a log.

use super::Token;
use kx_module_api::Redacted;

/// The group's and others' permission bits.
const OTHERS: u32 = 0o077;

/// The token `text` holds: one word of the table's characters within its size; `None` for anything else.
pub(super) fn parse(text: &str, t: &Token) -> Option<Redacted<String>> {
    let word = text.trim();
    let fits =
        !word.is_empty() && word.len() <= t.max_bytes && word.chars().all(|c| t.chars.contains(c));
    fits.then(|| Redacted::new(word.to_owned()))
}

/// True when a file with `mode`, owned by `owner`, is a regular file of user `me` that no one else may read or write.
pub(super) fn private(is_file: bool, mode: u32, owner: u32, me: u32) -> bool {
    is_file && owner == me && mode & OTHERS == 0
}

#[cfg(target_os = "linux")]
pub(super) use linux::{keep, load};

#[cfg(target_os = "linux")]
mod linux {
    use super::{parse, private};
    use crate::wayland::Token;
    use kx_module_api::Redacted;
    use kx_platform_unix::folder::{self, guarded};
    use rustix::fs::{self as rfs, FileType, Mode, OFlags, Stat, fchmod, fstat};
    use rustix::io::Errno;
    use rustix::process::geteuid;
    use std::fs::File;
    use std::io::{self, ErrorKind, Read, Write};
    use std::os::fd::OwnedFd;
    use std::path::Path;

    /// How the data folder is opened: to read, as a folder, never through a link, closed in a started program.
    const DIR: OFlags = OFlags::RDONLY
        .union(OFlags::DIRECTORY)
        .union(OFlags::NOFOLLOW)
        .union(OFlags::CLOEXEC);

    /// The token kept in data folder `dir`; `None` when there is none, or it is not ours alone or not a token.
    pub(crate) fn load(dir: &Path, t: &Token) -> Option<Redacted<String>> {
        let file = folder::read(opened(dir).ok()?, &t.file).ok()?;
        mine(&file).ok()?;
        let cap = u64::try_from(t.max_bytes).ok()?.saturating_add(1);
        let mut text = String::new();
        file.take(cap).read_to_string(&mut text).ok()?;
        parse(&text, t)
    }

    /// Keeps `token` in data folder `dir`, owner-only; without one, or with one that is not a token, the old file goes.
    ///
    /// # Errors
    /// The OS's error, or `EACCES` when the folder or the file is not ours as it must be.
    pub(crate) fn keep(dir: &Path, token: Option<&str>, t: &Token) -> io::Result<()> {
        let dir = opened(dir)?;
        let Some(token) = token.and_then(|w| parse(w, t)) else {
            return match folder::remove(&dir, &t.file) {
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                other => other,
            };
        };
        let mut file = folder::create(&dir, &t.file, t.mode, true)?;
        fchmod(&file, Mode::from_raw_mode(t.mode))?;
        mine(&file)?;
        file.write_all(token.expose().as_bytes())
    }

    /// Data folder `dir`, opened without following a link, when it is ours and no one else may write in it.
    fn opened(dir: &Path) -> io::Result<OwnedFd> {
        let fd = rfs::open(dir, DIR, Mode::empty())?;
        let st = fstat(&fd)?;
        let me = geteuid().as_raw();
        if guarded(kind(&st).is_dir(), st.st_mode, st.st_uid, me) {
            Ok(fd)
        } else {
            Err(Errno::ACCESS.into())
        }
    }

    /// `Ok` when `file` is a regular file of ours that no one else may read or write.
    fn mine(file: &File) -> io::Result<()> {
        let st = fstat(file)?;
        let me = geteuid().as_raw();
        if private(kind(&st).is_file(), st.st_mode, st.st_uid, me) {
            Ok(())
        } else {
            Err(Errno::ACCESS.into())
        }
    }

    /// The kind of entry `st` describes.
    fn kind(st: &Stat) -> FileType {
        FileType::from_raw_mode(st.st_mode)
    }
}
