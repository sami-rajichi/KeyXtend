//! The building PC's own folders and names, and the flags that keep the folders out of a shipped program: both
//! compilers write a file's path into panics, asserts and logs, so each folder gets a plain word in its place
//! (`[private]` in the settings).

mod table;

pub(crate) use self::table::{CppFlag, PrivateConfig};

use std::path::{Component, MAIN_SEPARATOR, Path, PathBuf};
use std::process::Command;

use self::table::{FROM, TO};
use super::StageConfig;
use crate::devtools::config::DevSetup;
use crate::devtools::{DevError, paths};

/// rustc's flag that writes one folder as another; its last match counts.
const REMAP: &str = "--remap-path-prefix";

/// One folder of the building PC and the word shipped texts name it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Folder {
    /// The word.
    pub word: String,
    /// The folder.
    pub path: PathBuf,
    /// True for the person's home, which only a program we build could name; others' texts may hold a look-alike.
    pub personal: bool,
}

/// A name of the building person or PC, which only a program we build could hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name {
    /// The word for what it names.
    pub word: String,
    /// The name.
    pub text: String,
    /// True if it counts only as a folder's name, false if as any whole word.
    pub folder: bool,
}

/// What of the building PC no shipped file may name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Private {
    /// Its folders, each after any that holds it.
    pub folders: Vec<Folder>,
    /// The person's user names and the PC's.
    pub names: Vec<Name>,
}

impl Private {
    /// The folders and names of this PC, each home with its `short` name; without a home folder nothing could be
    /// checked, so that fails.
    pub(crate) fn find(
        setup: &DevSetup,
        config: &StageConfig,
        env: impl Fn(&str) -> Option<String>,
        short: impl Fn(&Path) -> Result<Option<PathBuf>, DevError>,
    ) -> Result<Self, DevError> {
        let table = &config.private;
        let dir = |key: &String| env(key).map(PathBuf::from).filter(|p| is_folder(p));
        let homes: Vec<PathBuf> = table.home.iter().filter_map(dir).collect();
        let first = table.home.first().cloned().unwrap_or_default();
        if homes.is_empty() {
            return Err(DevError::MissingEnv(first));
        }
        let mut personal = Vec::new();
        for home in &homes {
            personal.extend([Some(home.clone()), short(home)?].into_iter().flatten());
        }
        // Qt's qmake sits in its `bin` folder.
        let qt = dir(&config.qmake_env).and_then(|q| q.ancestors().nth(2).map(Path::to_path_buf));
        let words = &table.words;
        let tools = table.tools.iter();
        let tools = tools.filter_map(|(word, key)| Some((word, dir(key)?, false)));
        let places = personal.into_iter().map(|h| (&words.home, h, true));
        let places = places
            .chain(qt.filter(|q| is_folder(q)).map(|q| (&words.qt, q, false)))
            .chain([(&words.root, setup.root.clone(), false)])
            .chain([(&words.target, setup.target.clone(), false)])
            .chain(tools);
        Ok(Self {
            folders: sorted(places),
            names: names(table, &homes, &env),
        })
    }

    /// rustc's flags that write each folder as its word; its last match counts, so the narrowest folder comes last.
    pub(crate) fn rust_flags(&self) -> Vec<String> {
        let map = |f: &Folder| {
            [
                REMAP.to_string(),
                format!("{}={}", paths::text(&f.path), f.word),
            ]
        };
        self.folders.iter().flat_map(map).collect()
    }

    /// The C++ compiler's flags that do the same, joined with spaces. Where the compiler reads no quotes, a folder with
    /// a space gets no flag, and the leak check refuses what its path stays in.
    pub(crate) fn cpp_flags(&self, cpp: &CppFlag) -> String {
        let flag = |f: &Folder| {
            let from = paths::text(&f.path).replace(MAIN_SEPARATOR, "/");
            (cpp.spaces || !from.contains(char::is_whitespace))
                .then(|| cpp.flag.replace(FROM, &from).replace(TO, &f.word))
        };
        let mut flags: Vec<String> = self.folders.iter().filter_map(flag).collect();
        if cpp.first {
            flags.reverse();
        }
        flags.join(" ")
    }
}

/// The short name Windows keeps for `folder`, from the table's command for this system; none where it keeps none.
pub(crate) fn short_name(
    table: &PrivateConfig,
    folder: &Path,
) -> Result<Option<PathBuf>, DevError> {
    let command = table.short.get(std::env::consts::OS).map(Vec::as_slice);
    let Some([program, args @ ..]) = command else {
        return Ok(None);
    };
    let step = format!("{program} {}", args.join(" "));
    let out = Command::new(program)
        .args(args)
        .current_dir(folder)
        .output();
    let out = out.map_err(|e| DevError::Spawn {
        program: step.clone(),
        reason: e.to_string(),
    })?;
    let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let short = PathBuf::from(&said);
    if !out.status.success() || !short.is_absolute() {
        return Err(DevError::Failed { step, detail: said });
    }
    Ok((short != folder).then_some(short))
}

/// The user names, from their variables and the `homes`' own names, then the PC's, from its variables and its file.
fn names(
    table: &PrivateConfig,
    homes: &[PathBuf],
    env: impl Fn(&str) -> Option<String>,
) -> Vec<Name> {
    let last = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let users = table.user.iter().filter_map(|key| env(key));
    let users = users.chain(homes.iter().filter_map(last));
    let file = table
        .pc_file
        .as_ref()
        .and_then(|f| std::fs::read_to_string(f).ok());
    let pcs = table.pc.iter().filter_map(|key| env(key)).chain(file);
    let words = &table.words;
    let users = once(users).into_iter().map(|text| Name {
        word: words.user.clone(),
        text,
        folder: true,
    });
    let pcs = once(pcs).into_iter().map(|text| Name {
        word: words.pc.clone(),
        text,
        folder: false,
    });
    users.chain(pcs).collect()
}

/// True if `path` is absolute and names more than a disk.
fn is_folder(path: &Path) -> bool {
    path.is_absolute() && path.components().any(|c| matches!(c, Component::Normal(_)))
}

/// Each of `places` once, by its word, path and whether it is personal, the shorter paths first, so a folder comes
/// after any that holds it.
fn sorted<'a>(places: impl Iterator<Item = (&'a String, PathBuf, bool)>) -> Vec<Folder> {
    let mut folders: Vec<Folder> = Vec::new();
    for (word, path, personal) in places {
        let path = paths::normalize(&path);
        if folders.iter().all(|f| f.path != path) {
            let word = word.clone();
            folders.push(Folder {
                word,
                path,
                personal,
            });
        }
    }
    folders.sort_by_key(|f| f.path.components().count());
    folders
}

/// Each of `names` once, trimmed, in the order they came.
fn once(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for name in names.map(|n| n.trim().to_string()) {
        if !name.is_empty() && !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept
}

#[cfg(test)]
mod tests;
