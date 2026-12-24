//! The folders these tools fill: a list beside each names the files put in it, and only a folder holding nothing else
//! is ever emptied.

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{DevError, paths};

/// The list's name is the folder's with this added; it lies beside the folder, so it never ships.
const LIST: &str = ".files";
/// What ends each name in the list.
const END: &str = "\n";

/// Where the list of `folder`'s files is.
fn list(folder: &Path) -> PathBuf {
    let mut name = folder.as_os_str().to_owned();
    name.push(LIST);
    PathBuf::from(name)
}

/// Empties `folder` and lists the `files` about to be put in it, by their path inside it.
pub(crate) fn begin<'a>(
    folder: &Path,
    files: impl Iterator<Item = &'a PathBuf>,
) -> Result<(), DevError> {
    clear(folder)?;
    if let Some(parent) = folder.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let names: Vec<String> = files.map(|f| paths::text(f)).collect();
    Ok(std::fs::write(list(folder), names.join(END))?)
}

/// Adds `files` to the list of `folder`, which another tool filled first, so that tool's next start empties them too.
pub(crate) fn add<'a>(
    folder: &Path,
    files: impl Iterator<Item = &'a PathBuf>,
) -> Result<(), DevError> {
    // Only a missing list is empty; one that does not read stays, and so does the folder.
    let listed = match std::fs::read_to_string(list(folder)) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        read => read?,
    };
    let mut names: Vec<String> = listed
        .split(END)
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect();
    for name in files.map(|f| paths::text(f)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(std::fs::write(list(folder), names.join(END))?)
}

/// Removes `folder` and its list, if it holds only files the list names and no link; else it stays whole.
pub(crate) fn clear(folder: &Path) -> Result<(), DevError> {
    if check(folder)? {
        let stays = |e| DevError::Io(format!("{} stays: {e}", paths::text(folder)));
        std::fs::remove_dir_all(folder).map_err(stays)?;
    }
    match std::fs::remove_file(list(folder)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Whether `folder` is there; fails unless it may be emptied: on a link, on anything but a folder, and on the first
/// file in it that its list does not name.
pub(crate) fn check(folder: &Path) -> Result<bool, DevError> {
    let Ok(meta) = std::fs::symlink_metadata(folder) else {
        return Ok(false);
    };
    if meta.file_type().is_symlink() {
        return Err(DevError::Link(paths::text(folder)));
    }
    if !meta.is_dir() {
        return Err(DevError::Foreign(paths::text(folder)));
    }
    // Without a list nothing in the folder is known, so any file refuses it.
    let listed = std::fs::read_to_string(list(folder)).unwrap_or_default();
    let listed: BTreeSet<&str> = listed.split(END).collect();
    let files = paths::files(folder)?;
    match files
        .iter()
        .find(|f| !listed.contains(paths::text(f).as_str()))
    {
        Some(file) => Err(DevError::Foreign(paths::text(&folder.join(file)))),
        None => Ok(true),
    }
}

#[cfg(test)]
mod tests;
