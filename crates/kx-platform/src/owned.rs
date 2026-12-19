//! Folders for the owner alone on Unix (P15): the data folder and the Snips folder take the mode `owned.toml` names,
//! so no other user can list or read them. Windows makes its own guarded folders in its adapter.

use serde::Deserialize;
use std::sync::LazyLock;
#[cfg(unix)]
use {
    std::fs::{self, DirBuilder},
    std::io::{self, ErrorKind},
    std::os::unix::fs::DirBuilderExt,
    std::path::Path,
};

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("owned.toml");

/// The table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    folder_mode: u32,
}

/// The mode, read once; `None` only if the compiled-in table did not parse, which its test rules out.
static MODE: LazyLock<Option<u32>> =
    LazyLock::new(|| toml::from_str::<Table>(TABLE).ok().map(|t| t.folder_mode));

/// The mode an owner-only folder takes, as the table names it.
#[must_use]
pub fn mode() -> Option<u32> {
    *MODE
}

/// Makes `dir`, whose parent exists, for its owner alone; `AlreadyExists` when it is there.
///
/// # Errors
/// When the system refuses, or `InvalidData` if the table did not parse.
#[cfg(unix)]
pub fn guarded(dir: &Path) -> io::Result<()> {
    let mode = mode().ok_or(ErrorKind::InvalidData)?;
    DirBuilder::new().mode(mode).create(dir)
}

/// Makes `dir` for its owner alone, and any missing parent as usual; nothing when `dir` is there already.
///
/// # Errors
/// When the system refuses.
#[cfg(unix)]
pub fn folder(dir: &Path) -> io::Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    dir.parent().map_or(Ok(()), fs::create_dir_all)?;
    match guarded(dir) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists && dir.is_dir() => Ok(()),
        made => made,
    }
}

/// Makes the app's data folder `dir` for its owner alone on Unix, before anything writes there; Windows' folder rights
/// come from its adapter, so it does nothing there. A folder it cannot make shows at the first save, which says so.
pub fn data_folder(dir: &std::path::Path) {
    #[cfg(unix)]
    let _ = folder(dir);
    #[cfg(not(unix))]
    let _ = dir;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_gives_the_owner_alone_every_right() {
        assert_eq!(mode(), Some(0o700));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_and_its_missing_parents_are_made_once_the_folder_for_its_owner() {
        use kx_test_support::tempdir::TempDir;
        use std::os::unix::fs::PermissionsExt;
        let root = TempDir::new("owned").unwrap();
        let dir = root.path().join("share").join("app");
        data_folder(&dir);
        let rights = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(rights, 0o700);
        folder(&dir).unwrap();
        assert_eq!(guarded(&dir).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
}
