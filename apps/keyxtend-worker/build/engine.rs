//! The engine's Linux libraries beside the worker (ADR-0101): the build copies them from the folders the engine's crate
//! hands on into the profile's folder, by the names the loader asks for, and the worker looks in its own folder.

use std::io;
use std::path::{Path, PathBuf};

/// The variables naming the engine's library folder and its processor variants' folder, set by the engine's crate.
pub const DIRS: [&str; 2] = [
    "DEP_TRANSCRIBE_CPP_RUNTIME_DIR",
    "DEP_TRANSCRIBE_CPP_MODULE_DIR",
];
/// The RUNPATH that makes the worker load its libraries from its own folder.
pub const OWN_FOLDER: &str = "$ORIGIN";
/// A Linux library's extension, alone or followed by version numbers, which a dot parts.
const LIB: &str = ".so";
const DOT: char = '.';
/// The folder a build script's output folder sits under, beside the profile's programs.
const BUILD_DIR: &str = "build";

/// True if `name` is a Linux library: it ends in `.so`, or `.so` follows the stem with version numbers after it.
pub fn is_lib(name: &str) -> bool {
    let versioned = name
        .split_once(&format!("{LIB}{DOT}"))
        .is_some_and(|(stem, v)| {
            !stem.is_empty()
                && v.split(DOT)
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    versioned || (name.len() > LIB.len() && name.ends_with(LIB))
}

/// The profile's folder, where cargo puts the programs: the parent of the `build` folder above `out`.
pub fn profile(out: &Path) -> Option<PathBuf> {
    let build = out
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == BUILD_DIR))?;
    build.parent().map(Path::to_path_buf)
}

/// Copies every library in `from` into `to`, links followed, and returns how many it copied.
///
/// # Errors
/// The first read or copy that fails.
pub fn copy(from: &Path, to: &Path) -> io::Result<usize> {
    let mut copied = 0;
    for entry in std::fs::read_dir(from)? {
        let path = entry?.path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        if name.as_deref().is_some_and(is_lib) && path.is_file() {
            std::fs::copy(&path, to.join(name.unwrap_or_default()))?;
            copied += 1;
        }
    }
    Ok(copied)
}
