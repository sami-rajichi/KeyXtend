//! The folder reveal's rule (ADR-0046): a folder on a fixed local drive, with no reparse point in it or above it, held
//! open while Explorer explores it, a verb only folders have. The shared rule is `kx_platform::folder`; only `win`
//! calls Windows.

use std::path::{Path, PathBuf};

use kx_module_api::ports::{FolderError, FolderPath};
use kx_platform::folder::hold_plain;
pub(crate) use kx_platform::folder::{Disk, Found};

/// A drive path's forward separator, which the shell may read apart from `BACKSLASH`.
const SLASH: char = '/';
/// The separator every check and the shell are handed.
const BACKSLASH: &str = "\\";

/// What a path is from what a look without links tells: whether it is a folder and whether it is a reparse point.
pub(crate) const fn found(is_dir: bool, reparse: bool) -> Found {
    match (is_dir, reparse) {
        (_, true) => Found::Linked,
        (true, false) => Found::Folder,
        (false, false) => Found::Other,
    }
}

/// The shell calls behind the folder reveal, over the disk's: Windows in `win`, a recorder in tests.
pub(crate) trait Plain: Disk {
    /// The running file manager's shell object.
    type Shell;

    /// The running file manager's shell object, or the code that refused it.
    fn shell(&self) -> Result<Self::Shell, i32>;

    /// Asks `shell` to explore `folder`, or gives the code that refused it.
    fn explore(&self, shell: &Self::Shell, folder: &Path) -> Result<(), i32>;
}

/// Shows `folder` only when it is plain: `BadPath` off a fixed local drive, then `Linked` or `Missing` for any part
/// from the drive down, all before the shell is asked; else `Refused` when the shell says no.
pub(crate) fn show_plain<O: Plain>(os: &O, folder: &FolderPath) -> Result<(), FolderError> {
    let text = folder.expose().to_string_lossy().replace(SLASH, BACKSLASH);
    let path = PathBuf::from(text);
    let _held = hold_plain(os, &path)?;
    let shell = os.shell().map_err(FolderError::Refused)?;
    os.explore(&shell, &path).map_err(FolderError::Refused)
}

#[cfg(test)]
mod tests;
