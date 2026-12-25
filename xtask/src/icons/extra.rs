//! Files in the made files' folders that the icon tool does not make, such as a size the settings dropped, which a
//! package would ship.

use std::path::{Path, PathBuf};

use super::config::IconsConfig;
use super::made::{ICNS_EXT, ICO_EXT, Made};
use super::{IconError, place};
use crate::devtools::DevError;
use crate::devtools::paths::{self, SEP, join_rel, text};

/// Each file that stands among `made` under `root` but is not one of them, as the settings write paths: any in Linux's
/// icon theme, and any icon in Windows' and the Mac's folders, whose other files are not this tool's.
pub(super) fn find(
    root: &Path,
    config: &IconsConfig,
    made: &[Made],
) -> Result<Vec<String>, IconError> {
    let folder = |rel: &str| join_rel(root.to_path_buf(), rel);
    let failed = |dir: &Path, e: DevError| IconError::Io(format!("{}: {e}", text(dir)));
    let mut found = Vec::new();
    for (out, ext) in [
        (&config.windows.out, ICO_EXT),
        (&config.macos.out, ICNS_EXT),
    ] {
        let dir = folder(out);
        found.extend(of_type(&dir, ext).map_err(|e| failed(&dir, e))?);
    }
    let theme = folder(&config.linux.out);
    found.extend(all(&theme).map_err(|e| failed(&theme, e))?);
    let made: Vec<PathBuf> = made.iter().map(|file| place(root, file)).collect();
    found.retain(|path| !made.contains(path));
    Ok(found.iter().map(|path| rel(root, path)).collect())
}

/// `path` from `root`, with `/` between its parts.
fn rel(root: &Path, path: &Path) -> String {
    let path = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
    parts.join(&SEP.to_string())
}

/// The files in `dir` itself whose type is `ext` in any letter case, sorted; none when there is no such folder.
fn of_type(dir: &Path, ext: &str) -> Result<Vec<PathBuf>, DevError> {
    let mut found = Vec::new();
    if !dir.exists() {
        return Ok(found);
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let typed = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(ext));
        if typed && !path.is_dir() {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Every file under `dir`, sorted; none when there is no such folder, and a link is refused.
fn all(dir: &Path) -> Result<Vec<PathBuf>, DevError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let files = paths::files(dir)?;
    Ok(files.into_iter().map(|rel| dir.join(rel)).collect())
}
