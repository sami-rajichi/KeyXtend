//! Start at sign-in on Linux (ADR-0110): the desktop entry in the person's autostart folder, over the package's one for
//! everyone. A desktop's own page turns an entry off in the person's file, which is read and never undone.

mod entry;
mod written;

use crate::{layouts, session};
use entry::Entry;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{SignIn, SignInState, UiError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("signin.toml");

/// The shipped table; a test proves it reads, and one that does not hides the row.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The table (`signin.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    file: String,
    temp: String,
    folder: String,
    dirs_var: String,
    dirs_split: String,
    dirs: String,
    path_var: String,
    kept: String,
    max_bytes: u64,
    entry: String,
    shown: BTreeMap<String, String>,
    keys: Keys,
}

/// The entry's group and keys.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Keys {
    group: String,
    exec: String,
    hidden: String,
    enabled: String,
    only: String,
    not: String,
    split: String,
}

/// Where the session looks for entries and programs, and the desktops it names.
#[derive(Clone, Debug, Default)]
struct Places {
    /// The person's own autostart folder.
    own: PathBuf,
    /// The whole PC's, the most important first.
    whole: Vec<PathBuf>,
    desktops: Vec<String>,
    path: OsString,
}

impl Places {
    /// The places the variables `var` name; `None` without an absolute config or home folder.
    fn read(t: &Table, var: impl Fn(&str) -> Option<OsString>) -> Option<Self> {
        let layouts = layouts::TABLE.as_ref()?;
        let own = layouts.config_dir(&var)?.join(&t.folder);
        let listed = var(&t.dirs_var).and_then(|v| v.into_string().ok());
        let listed = listed.filter(|v| !v.is_empty());
        let listed = listed.unwrap_or_else(|| t.dirs.clone());
        let whole = listed.split(t.dirs_split.as_str()).map(Path::new);
        let whole = whole.filter(|p| p.is_absolute()).map(|p| p.join(&t.folder));
        Some(Self {
            own,
            whole: whole.collect(),
            desktops: session::desktops(&var),
            path: var(&t.path_var).unwrap_or_default(),
        })
    }
}

/// The start at sign-in of one program.
#[derive(Clone, Debug)]
pub struct LinuxSignIn {
    /// The program's path; none when the system did not tell it.
    program: Option<PathBuf>,
    places: Option<Places>,
}

impl LinuxSignIn {
    /// The start at sign-in of the program that runs now, in this session.
    #[must_use]
    pub fn current() -> Self {
        let places = TABLE
            .as_ref()
            .and_then(|t| Places::read(t, |name| env::var_os(name)));
        Self {
            program: env::current_exe().ok(),
            places,
        }
    }

    /// The table, the program and the places, for a call that needs them.
    fn needed(&self) -> Result<(&'static Table, &Path, &Places), UiError> {
        let all = || {
            Some((
                TABLE.as_ref()?,
                self.program.as_deref()?,
                self.places.as_ref()?,
            ))
        };
        all().ok_or(UiError::Refused(NOT_BUILT))
    }

    /// How `entry` starts this copy: with our flag when true, without it when false; `None` when it does not.
    fn ours(entry: &Entry, program: &Path, places: &Places) -> Option<bool> {
        let command = entry.command.as_ref()?;
        let named = found(&command.program, places)?;
        same(&named, program).then_some(command.flagged)
    }
}

impl SignIn for LinuxSignIn {
    fn offered(&self) -> bool {
        self.needed().is_ok()
    }

    /// The first folder's entry hides the rest; one that only turns the start off has no command, so the next one tells
    /// whose start it was.
    fn state(&self) -> Result<SignInState, UiError> {
        let (t, program, places) = self.needed()?;
        let mut off = false;
        for folder in std::iter::once(&places.own).chain(&places.whole) {
            let Some(entry) = read(t, folder)? else {
                continue;
            };
            off |= entry.off(&places.desktops);
            if entry.command.is_none() && off {
                continue;
            }
            return Ok(match (Self::ours(&entry, program, places), off) {
                (None, _) => SignInState::Absent,
                (Some(_), true) => SignInState::TurnedOff,
                (Some(true), false) => SignInState::Starts,
                (Some(false), false) => SignInState::Always,
            });
        }
        Ok(SignInState::Absent)
    }

    fn add(&self) -> Result<(), UiError> {
        let (t, program, places) = self.needed()?;
        let program = program.to_str().filter(|p| !p.contains(char::is_control));
        let program = program.ok_or(UiError::Refused(NOT_BUILT))?;
        let text = written::entry(&t.entry, &t.shown, program);
        write(t, &places.own, &text).map_err(|e| refused(&e))
    }

    /// An entry the desktop's page turned off stays, as it also hides the package's.
    fn remove(&self) -> Result<(), UiError> {
        let (t, program, places) = self.needed()?;
        let own = read(t, &places.own)?;
        let ours = |e: Entry| Self::ours(&e, program, places).is_some() && !e.off(&places.desktops);
        if !own.is_some_and(ours) {
            return Ok(());
        }
        match fs::remove_file(places.own.join(&t.file)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(refused(&e)),
            _ => Ok(()),
        }
    }

    /// True in the folder the one command made (ADR-0112), which keeps the command's script above the program's folder,
    /// while the person has no entry of their own, which may be one that turns the start off. A package brings its own.
    fn adds_at_first(&self) -> bool {
        self.needed().is_ok_and(|(t, program, places)| {
            let folder = program.parent().and_then(Path::parent);
            folder.is_some_and(|f| f.join(&t.kept).is_file())
                && read(t, &places.own).is_ok_and(|e| e.is_none())
        })
    }
}

/// The entry in autostart folder `folder`; `None` when there is none, or when its name is a folder's or a pipe's.
fn read(t: &Table, folder: &Path) -> Result<Option<Entry>, UiError> {
    let path = folder.join(&t.file);
    let gone = [ErrorKind::NotFound, ErrorKind::NotADirectory];
    let plain = |m: fs::Metadata| m.is_file().then(|| File::open(&path)).transpose();
    let file = match fs::metadata(&path).and_then(plain) {
        Ok(Some(file)) => file,
        Ok(None) => return Ok(None),
        Err(e) if gone.contains(&e.kind()) => return Ok(None),
        Err(e) => return Err(refused(&e)),
    };
    let mut bytes = Vec::new();
    let got = file.take(t.max_bytes).read_to_end(&mut bytes);
    got.map_err(|e| refused(&e))?;
    Ok(Some(Entry::read(&String::from_utf8_lossy(&bytes), &t.keys)))
}

/// Writes `text` as the entry in `folder`, which is made when missing; the old entry stays until the new one is whole.
fn write(t: &Table, folder: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temp = folder.join(&t.temp);
    let done = fs::write(&temp, text).and_then(|()| fs::rename(&temp, folder.join(&t.file)));
    if done.is_err() {
        let _ = fs::remove_file(&temp);
    }
    done
}

/// The file the command's `program` starts: its own path, or the first in the session's program folders.
fn found(program: &str, places: &Places) -> Option<PathBuf> {
    let path = Path::new(program);
    if path.components().count() > 1 {
        return Some(path.to_path_buf());
    }
    env::split_paths(&places.path)
        .map(|dir| dir.join(path))
        .find(|p| p.is_file())
}

/// True when `a` and `b` are one file, through any link, as a package may link its program into `/usr/bin`.
fn same(a: &Path, b: &Path) -> bool {
    let real = |p: &Path| fs::canonicalize(p).ok();
    a == b || real(a).is_some_and(|a| Some(a) == real(b))
}

/// `e` as a refused request, with the system's own code.
fn refused(e: &io::Error) -> UiError {
    UiError::Refused(e.raw_os_error().unwrap_or(NOT_BUILT))
}

/// The shipped table, for the tests.
#[cfg(test)]
fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped table reads")
}

#[cfg(test)]
mod tests;
