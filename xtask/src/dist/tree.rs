//! What a Linux package is laid out from: its files, texts and links by their place, put in a folder of its own outside
//! the project with each one's rights, and timed by the commit it is made from, so the same input gives the same bytes.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use super::DistError;
use crate::dco::git;
use crate::devtools::{DevError, paths};

/// What the folder is called, before this process's id and how many it made before.
const TREE: &str = "kx-dist-";
static MADE: AtomicU32 = AtomicU32::new(0);
/// The rights of a folder or a program, and of any other file.
const RUNS: u32 = 0o755;
const PLAIN: u32 = 0o644;
/// What asks git for a commit's time, in seconds and as a day, and for its whole name.
const LOG: [&str; 3] = ["log", "-1", "--format=%ct %cs %H"];

/// One thing of the package.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Item {
    /// Its path from the root, without a slash before it.
    pub at: String,
    pub what: What,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum What {
    /// A staged file, a program when it runs.
    File { from: PathBuf, runs: bool },
    /// A made text.
    Text(String),
    /// A made text that runs.
    Script(String),
    /// A link to another place of the system.
    Link(String),
}

/// Every folder the `items` lie in, by its path from the root.
pub(super) fn folders<'a>(items: impl Iterator<Item = &'a Item>) -> BTreeSet<String> {
    let places = items.map(|i| Path::new(&i.at));
    let above = places.flat_map(|at| at.ancestors().skip(1));
    let named = above.filter(|a| !a.as_os_str().is_empty());
    named.map(paths::text).collect()
}

/// The commit a package is made from, which times its files and names the parts list.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Commit {
    /// Its time in seconds since 1970.
    pub time: u64,
    /// Its day, as `YYYY-MM-DD`.
    pub date: String,
    /// Its whole name in git.
    pub hash: String,
}

impl Commit {
    /// The commit git told as `said`.
    fn read(said: &str) -> Option<Self> {
        let [time, date, hash] = said.split_whitespace().collect::<Vec<_>>()[..] else {
            return None;
        };
        let digits = |c: char| c.is_ascii_digit();
        let day = date
            .split('-')
            .map(|n| n.chars().all(digits).then_some(n.len()));
        let whole = day.eq([Some(4), Some(2), Some(2)]);
        let named = hash.chars().all(|c| c.is_ascii_hexdigit());
        (whole && named).then_some(Self {
            time: time.parse().ok()?,
            date: date.to_owned(),
            hash: hash.to_owned(),
        })
    }
}

/// The last commit of the project at `root`.
pub(super) fn commit(root: &Path) -> Result<Commit, DistError> {
    let said = run(git::git_command(Some(root)).args(LOG))?;
    Commit::read(&said).ok_or_else(|| DistError::Text("the commit's time".into()))
}

/// What `command` prints, or its own words when it fails.
pub(super) fn run(command: &mut Command) -> Result<String, DistError> {
    let program = command.get_program().to_string_lossy().into_owned();
    let out = command.output().map_err(|e| DevError::Spawn {
        program: program.clone(),
        reason: e.to_string(),
    })?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let detail = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    Err(DevError::Failed {
        step: program,
        detail,
    }
    .into())
}

/// The folder a package's tree is laid out in, removed when dropped.
pub(super) struct Tree(PathBuf);

impl Tree {
    /// The `items` laid out in a new folder in the system's own for temporary files; one already there is refused, never
    /// emptied. Each folder and file has its rights, whatever this account's own defaults are.
    pub(super) fn of<'a>(items: impl Iterator<Item = &'a Item> + Clone) -> io::Result<Self> {
        let n = MADE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("{TREE}{}-{n}", std::process::id()));
        std::fs::create_dir(&path)?;
        let tree = Self(path);
        allow(&tree.0, RUNS)?;
        for folder in &folders(items.clone()) {
            tree.folder(folder)?;
        }
        for item in items {
            tree.put(item)?;
        }
        Ok(tree)
    }

    /// Where it is.
    pub(super) fn path(&self) -> &Path {
        &self.0
    }

    /// Lays `item` out, whose folders are there.
    fn put(&self, item: &Item) -> io::Result<()> {
        let to = self.at(&item.at);
        match &item.what {
            What::File { from, runs } => {
                std::fs::copy(from, &to)?;
                allow(&to, if *runs { RUNS } else { PLAIN })
            }
            What::Text(text) => written(&to, text, PLAIN),
            What::Script(text) => written(&to, text, RUNS),
            What::Link(place) => link(place, &to),
        }
    }

    /// Makes the folder `rel`, whose parents are there, as the folders come in order.
    fn folder(&self, rel: &str) -> io::Result<()> {
        let path = self.at(rel);
        std::fs::create_dir(&path)?;
        allow(&path, RUNS)
    }

    /// The place of `rel` in the tree.
    fn at(&self, rel: &str) -> PathBuf {
        paths::join_rel(self.0.clone(), rel)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        // What stays lies among the temporary files, which the system clears.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes `text` to `path` with the rights `mode`.
fn written(path: &Path, text: &str, mode: u32) -> io::Result<()> {
    std::fs::write(path, text)?;
    allow(path, mode)
}

/// Gives `path` the rights `mode`.
#[cfg(unix)]
fn allow(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

/// Makes the link `at` to `place`.
#[cfg(unix)]
fn link(place: &str, at: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(place, at)
}

/// Windows has no such rights, and no package is built there.
#[cfg(not(unix))]
fn allow(_: &Path, _: u32) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Windows makes no such link without rights, and no package is built there.
#[cfg(not(unix))]
fn link(_: &str, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests;
