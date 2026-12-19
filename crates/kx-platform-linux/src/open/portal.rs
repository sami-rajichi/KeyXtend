//! The portal side of folders and links: each ask goes to the XDG `OpenURI` portal over the session bus and waits the
//! table's time at most. A folder goes as a descriptor held open, never as a name, so it cannot change on the way.

use super::{Sent, TABLE, Table};
use crate::bus::Bus;
use kx_module_api::ports::{FolderError, FolderPath, FolderReveal, Link, LinkError, WebLink};
use kx_platform::absent::NOT_BUILT;
use kx_platform::folder::{Disk, Found, hold_plain};
use kx_platform::ui::{Reveal, RevealError};
use rustix::fs::{CWD, Mode, OFlags, ResolveFlags, fstatfs, open, openat2};
use rustix::io::Errno;
use std::collections::HashMap;
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use zbus::{DBusError, DynamicType, Fd, Variant};

/// How every folder is held: by path only, which reads nothing, a folder or nothing, and never passed to a child.
const HELD: OFlags = OFlags::PATH.union(OFlags::DIRECTORY).union(OFlags::CLOEXEC);

/// Shows a folder in the user's file manager, as the clipboard panel's Open folder asks.
#[derive(Default)]
pub struct LinuxReveal(Portal);

impl Reveal for LinuxReveal {
    fn show(&self, folder: &Path) -> Result<(), RevealError> {
        let t = TABLE.as_ref().ok_or(RevealError::Refused(NOT_BUILT))?;
        let held = reveal_hold(folder)?;
        match self.0.file(t, &held).code(t) {
            None => Ok(()),
            Some(code) => Err(RevealError::Refused(code)),
        }
    }
}

/// Shows a folder in the user's file manager only when it is plain, on a fixed local disk with no link in or above it
/// (ADR-0046, ADR-0062).
#[derive(Default)]
pub struct LinuxFolderReveal(Portal);

impl FolderReveal for LinuxFolderReveal {
    fn show(&self, folder: &FolderPath) -> Result<(), FolderError> {
        let t = TABLE.as_ref().ok_or(FolderError::Refused(NOT_BUILT))?;
        let held = hold_plain(&LinuxDisk(t), folder.expose())?;
        match self.0.file(t, &held).code(t) {
            None => Ok(()),
            Some(code) => Err(FolderError::Refused(code)),
        }
    }
}

/// Opens https links in the user's default browser.
#[derive(Default)]
pub struct LinuxWebLink(Portal);

impl WebLink for LinuxWebLink {
    /// Checks the link again by the port's rules, so only an https link reaches the portal.
    fn open(&self, link: &Link) -> Result<(), LinkError> {
        let link = Link::new(link.expose().to_owned())?;
        let t = TABLE.as_ref().ok_or(LinkError::Unavailable)?;
        let body = (t.portal.parent.as_str(), link.expose(), options());
        self.0.ask(t, &t.portal.uri, &body).link(t)
    }
}

/// The session bus the asks go over, joined at the first.
#[derive(Default)]
struct Portal {
    bus: Bus,
}

impl Portal {
    /// Asks the portal to open the folder `held`, by its descriptor.
    fn file(&self, t: &Table, held: &OwnedFd) -> Sent {
        let body = (t.portal.parent.as_str(), Fd::from(held.as_fd()), options());
        self.ask(t, &t.portal.file, &body)
    }

    /// Calls the portal's `method` with `body`; `Taken` once it answers a request.
    fn ask<B>(&self, t: &Table, method: &str, body: &B) -> Sent
    where
        B: serde::Serialize + DynamicType,
    {
        let Some(bus) = self.bus.get(t.wait()) else {
            return Sent::Lost;
        };
        let p = &t.portal;
        let ask = bus.call_method(
            Some(p.bus.as_str()),
            p.path.as_str(),
            Some(p.interface.as_str()),
            method,
            body,
        );
        match zbus::block_on(ask) {
            Ok(_) => Sent::Taken,
            Err(e) => sent(t, &e),
        }
    }
}

/// No options: the portal picks the user's default program.
fn options() -> HashMap<&'static str, Variant<'static>> {
    HashMap::new()
}

/// What a failed call means: an error the bus or the portal named, else a lost bus or wait.
fn sent(t: &Table, e: &zbus::Error) -> Sent {
    let verdict = |name: &str| {
        if t.no_portal(name) {
            Sent::NoPortal
        } else {
            Sent::Refused
        }
    };
    match e {
        zbus::Error::MethodError(name, ..) => verdict(name.as_str()),
        zbus::Error::FDO(fdo) => verdict(fdo.name().as_str()),
        _ => Sent::Lost,
    }
}

/// The ui's reveal: `folder` held, through links, when it is a whole path to a folder, as Windows' reveal checks.
fn reveal_hold(folder: &Path) -> Result<OwnedFd, RevealError> {
    if !folder.is_absolute() {
        return Err(RevealError::Missing);
    }
    open(folder, HELD, Mode::empty()).map_err(|_| RevealError::Missing)
}

/// The Linux disk: looks that follow no link, and folders held through no link at all.
struct LinuxDisk(&'static Table);

impl Disk for LinuxDisk {
    type Hold = OwnedFd;

    /// Only a whole path; the disk's kind is read from the held folder, so it is the one shown.
    fn local(&self, folder: &Path) -> bool {
        folder.is_absolute()
    }

    fn found(&self, path: &Path) -> Found {
        std::fs::symlink_metadata(path).map_or(Found::Other, |m| {
            let kind = m.file_type();
            if kind.is_symlink() {
                Found::Linked
            } else if kind.is_dir() {
                Found::Folder
            } else {
                Found::Other
            }
        })
    }

    /// `RESOLVE_NO_SYMLINKS` refuses a link in any part, even one made since the walk, and leaves no `O_NOFOLLOW`
    /// on the descriptor, which the portal refuses for an `O_PATH` one (`xdp_app_info_get_path_for_fd`).
    fn hold(&self, folder: &Path) -> Result<OwnedFd, Found> {
        let opened = openat2(CWD, folder, HELD, Mode::empty(), ResolveFlags::NO_SYMLINKS);
        let held = opened.map_err(|e| {
            if e == Errno::LOOP {
                Found::Linked
            } else {
                Found::Other
            }
        })?;
        let kind = fstatfs(&held).map_err(|_| Found::Other)?.f_type;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "A file system's magic number is 32 bits; `statfs` widens it to a `long`."
        )]
        let magic = kind as u32;
        if self.0.away(magic) {
            Err(Found::Away)
        } else {
            Ok(held)
        }
    }
}

#[cfg(test)]
mod tests;
