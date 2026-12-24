//! X11's helper libraries (XCB's util family), which Qt's X11 platform needs and some desktops lack (ADR-0112): staged
//! beside Qt's from the packages of the system that builds the stage. Each must be the reviewed file, by its SHA-256.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::os::Format;
use super::walk::Links;
use super::{Copy, StageError};
use crate::config::ConfigError;
use crate::devtools::{DevError, paths};
use crate::dist::sha256;

/// The digits of a SHA-256 in hex.
const DIGITS: usize = 64;

/// Where they come from and which ship.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Xcb {
    /// The folder of the building system's own libraries, by its whole path.
    pub from: String,
    /// Each library with its SHA-256 in lowercase hex; the import walk proves each one is needed.
    pub libs: BTreeMap<String, String>,
}

impl Xcb {
    /// Rejects a folder that is no whole path, an empty list, a library that is no plain name of `format`, and a hash
    /// that is none.
    pub(super) fn validate(&self, format: Format) -> Result<(), ConfigError> {
        const NAME: &str = "xcb";
        let whole = self.from.strip_prefix(paths::SEP);
        if !whole.is_some_and(paths::is_relative_plain) {
            return Err(ConfigError::Lacks(NAME, "a whole path"));
        }
        if self.libs.is_empty() {
            return Err(ConfigError::EmptyList(NAME));
        }
        if !self.libs.keys().all(|l| paths::is_plain_name(l)) {
            return Err(ConfigError::NotPlain(NAME));
        }
        if !self.libs.keys().all(|l| format.is_lib(Path::new(l))) {
            return Err(ConfigError::NotType(NAME, format.ext()));
        }
        let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
        let hash = |h: &String| h.len() == DIGITS && h.chars().all(hex);
        if self.libs.values().all(hash) {
            Ok(())
        } else {
            Err(ConfigError::Lacks(NAME, "a SHA-256 for each library"))
        }
    }

    /// The copies of the libraries from the folder `from` to the stage's libraries' folder `to`.
    pub(super) fn plan(&self, from: &Path, to: &Path) -> Vec<Copy> {
        let lib = |name: &String| Copy {
            from: from.join(name),
            to: to.join(name),
        };
        self.libs.keys().map(lib).collect()
    }

    /// Refuses the libraries in the folder `dir` of `stage` when one is not the reviewed file.
    pub(super) fn check(&self, stage: &Path, dir: &Path) -> Result<(), DevError> {
        for (name, want) in &self.libs {
            let file = dir.join(name);
            let path = stage.join(&file);
            let bytes = std::fs::read(&path)
                .map_err(|e| DevError::Io(format!("{}: {e}", paths::text(&path))))?;
            let got = sha256(&bytes);
            if got != *want {
                let by = paths::text(&file);
                return Err(StageError::NotReviewed { by, got }.into());
            }
        }
        Ok(())
    }

    /// True if the stage-relative `file` is one of them, in the libraries' folder `dir`.
    pub(super) fn holds(&self, file: &Path, dir: &Path) -> bool {
        let name = file.file_name().map(|n| n.to_string_lossy());
        file.parent() == Some(dir) && name.is_some_and(|n| self.libs.contains_key(&*n))
    }

    /// Refuses a staged file, by what it `needed`, that needs one of these, in the libraries' folder `dir`, but not each
    /// one that library asks for, as `read` tells of a staged file. These name no search folder, so the loader finds the
    /// second only because it loaded it for the file first.
    pub(super) fn guard(
        &self,
        needed: &[String],
        dir: &Path,
        read: impl Fn(&Path) -> Result<Links, DevError>,
    ) -> Result<(), DevError> {
        for name in needed.iter().filter(|n| self.libs.contains_key(*n)) {
            let file = dir.join(name);
            let own = read(&file)?.needed;
            let lost = |l: &&String| self.libs.contains_key(*l) && !needed.contains(l);
            if let Some(lib) = own.iter().find(lost) {
                let (by, lib) = (paths::text(&file), lib.clone());
                return Err(StageError::Unresolved { by, lib }.into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
