//! The portable folder's zip: the stage under one top folder, without the setup helper, which only an install runs,
//! with the agreement's texts among the notices and an empty `data` folder, which keeps the settings beside the program.

use std::path::{Component, Path, PathBuf};

use kx_platform::PORTABLE_DIR;

use super::zip::Zip;

/// What the portable zip holds.
pub(super) struct Portable<'a> {
    /// The stage, and each of its files by its path in it.
    pub stage: &'a Path,
    pub files: &'a [PathBuf],
    /// The helper, by its path in the stage, which stays out.
    pub helper: &'a Path,
    /// The folder the zip opens into.
    pub top: &'a str,
    /// Each language's agreement, made as text, and the folder they go to.
    pub agreements: &'a [(String, PathBuf)],
    pub agreement_dir: &'a str,
}

/// The zip's bytes, deflated at `level`.
pub(super) fn make(p: &Portable, level: u32) -> Result<Vec<u8>, String> {
    let mut zip = Zip::new(level);
    for file in p.files.iter().filter(|f| f.as_path() != p.helper) {
        zip.file(&name(&[p.top], file), &read(&p.stage.join(file))?)?;
    }
    for (_, made) in p.agreements {
        let file = made.file_name().map_or(made.as_path(), Path::new);
        zip.file(&name(&[p.top, p.agreement_dir], file), &read(made)?)?;
    }
    zip.folder(&name(&[p.top, PORTABLE_DIR], Path::new("")))?;
    zip.finish()
}

/// The zip's name for `file` under the folders `parents`.
pub(super) fn name(parents: &[&str], file: &Path) -> String {
    let parts = file.components().filter_map(|c| match c {
        Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
        _ => None,
    });
    let all: Vec<String> = parents
        .iter()
        .map(|p| (*p).to_owned())
        .chain(parts)
        .collect();
    all.join("/")
}

/// The bytes of `path`, or why they did not read.
fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests;
