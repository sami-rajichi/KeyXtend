//! The folder reveal's shared rule (ADR-0046, ADR-0062): a folder on a fixed local disk, with no link in it or above
//! it, held open while the file manager shows it. Pure over `Disk`; each adapter brings its own disk calls.

use kx_module_api::ports::FolderError;
use std::path::Path;

/// What a path is, read without following a link.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Found {
    /// A folder that exists and is no link.
    #[default]
    Folder,
    /// A link, a junction or another reparse point, which may lead anywhere.
    Linked,
    /// A folder on a network, removable or optical disk, or one a program serves as a disk.
    Away,
    /// Nothing, a file, or anything else.
    Other,
}

/// The disk calls behind the rule: each adapter's own, a recorder in tests.
pub trait Disk {
    /// A plain folder held open, so it stays the one checked while it is shown.
    type Hold;

    /// False when `folder` lies off a fixed local disk, so nothing on it is read.
    fn local(&self, folder: &Path) -> bool;

    /// What `path` is, read without following a link.
    fn found(&self, path: &Path) -> Found;

    /// Holds `folder` open when it is a plain folder, read without following a link; else what it is.
    ///
    /// # Errors
    /// What `folder` is when it is no plain folder on a fixed local disk.
    fn hold(&self, folder: &Path) -> Result<Self::Hold, Found>;
}

/// `folder` held when it is plain: `BadPath` off a fixed local disk, then `Linked` or `Missing` for any part from the
/// root down, all before the file manager is asked.
///
/// # Errors
/// `BadPath`, `Linked` or `Missing`, as above; never `Refused`, which is the file manager's.
pub fn hold_plain<D: Disk>(disk: &D, folder: &Path) -> Result<D::Hold, FolderError> {
    if !disk.local(folder) {
        return Err(FolderError::BadPath);
    }
    let mut above: Vec<&Path> = folder.ancestors().skip(1).collect();
    above.reverse();
    if let Some(odd) = above
        .into_iter()
        .map(|p| disk.found(p))
        .find(|f| *f != Found::Folder)
    {
        return Err(refusal(odd));
    }
    disk.hold(folder).map_err(refusal)
}

/// The error for a part that is not a plain folder on a fixed local disk.
const fn refusal(found: Found) -> FolderError {
    match found {
        Found::Linked => FolderError::Linked,
        Found::Away => FolderError::BadPath,
        Found::Folder | Found::Other => FolderError::Missing,
    }
}

#[cfg(test)]
mod tests;
