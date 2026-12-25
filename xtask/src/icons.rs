//! The `icons` subcommand: makes every size of the app's icons from its drawings, and checks that the made files still
//! match them.

mod config;
mod draw;
mod extra;
mod frame;
mod icns;
mod ico;
mod made;
#[cfg(test)]
mod tests;
pub(crate) mod wizard;

use std::fmt;
use std::path::{Path, PathBuf};

use self::config::IconsConfig;
use self::made::Made;
use crate::cli;
use crate::devtools::paths::{join_rel, text};
use crate::text::plural;
use crate::workspace::{self, LoadError};

/// Why `cargo xtask icons` failed.
#[derive(Debug)]
pub(crate) enum IconError {
    /// The workspace or the icon settings could not be loaded.
    Workspace(String),
    /// A drawing is missing or cannot be drawn.
    Drawing(String),
    /// A made file could not be written.
    Io(String),
    /// The folders do not hold just the files the drawings make.
    Wrong {
        /// Made files that are missing or differ from a fresh render, each with why.
        stale: Vec<String>,
        /// Files that no icon makes.
        extra: Vec<String>,
    },
}

impl From<LoadError> for IconError {
    fn from(err: LoadError) -> Self {
        Self::Workspace(err.to_string())
    }
}

impl fmt::Display for IconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Workspace(why) => write!(f, "workspace: {why}"),
            Self::Drawing(why) => write!(f, "icon drawing: {why}"),
            Self::Io(why) => write!(f, "file error: {why}"),
            Self::Wrong { stale, extra } => wrong(f, stale, extra),
        }
    }
}

/// Writes one line for each file of `stale` and `extra`, then what to do about each kind.
fn wrong(f: &mut fmt::Formatter<'_>, stale: &[String], extra: &[String]) -> fmt::Result {
    for file in stale {
        writeln!(f, "{file}")?;
    }
    for file in extra {
        writeln!(f, "{file}: no icon makes it")?;
    }
    let mut todo = Vec::new();
    if !stale.is_empty() {
        let again = count(stale.len());
        todo.push(format!(
            "{again} to make again with `cargo xtask {}`",
            cli::SUB_ICONS
        ));
    }
    if !extra.is_empty() {
        todo.push(format!("{} to remove by hand", count(extra.len())));
    }
    write!(f, "icons: {}", todo.join(", "))
}

/// Checks `[workspace.metadata.icons]` in `cargo metadata` JSON.
pub(crate) fn load(json: &str) -> Result<(), LoadError> {
    config::load(json).map(drop)
}

/// Linux's made files: their folder under the workspace root, and each one's path in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Theme {
    /// The icon theme's folder.
    pub from: String,
    /// The path of each file in it.
    pub files: Vec<String>,
}

/// Linux's made files, from `cargo metadata` JSON.
pub(crate) fn theme(json: &str) -> Result<Theme, LoadError> {
    let (_, config) = config::load(json)?;
    let names = config.made.iter().map(|icon| &icon.name);
    Ok(Theme {
        files: names.flat_map(|n| made::theme(n, &config.linux)).collect(),
        from: config.linux.out,
    })
}

/// Runs `cargo xtask icons`: makes every file, or with `check` compares each with a fresh render.
pub(crate) fn run(check: bool) -> Result<(), IconError> {
    let (root, config) = config::load(&workspace::metadata_json()?)?;
    let files = made::all(&root, &config)?;
    if !check {
        return make(&root, &config, &files);
    }
    compare(&root, &config, &files)?;
    println!("icons: {} as drawn", count(files.len()));
    Ok(())
}

/// `n` files, in words.
fn count(n: usize) -> String {
    format!("{n} {}", plural(n, "file"))
}

/// Writes each of `files` under `root`, then refuses the files there that no icon makes; it removes none.
fn make(root: &Path, config: &IconsConfig, files: &[Made]) -> Result<(), IconError> {
    write(root, files)?;
    println!("icons: wrote {}", count(files.len()));
    refuse(Vec::new(), extra::find(root, config, files)?)
}

/// Writes each of `files` under `root`.
fn write(root: &Path, files: &[Made]) -> Result<(), IconError> {
    for file in files {
        let path = place(root, file);
        let failed = |why: String| IconError::Io(format!("{}: {why}", text(&path)));
        let bytes = file.bytes().map_err(failed)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| failed(e.to_string()))?;
        }
        std::fs::write(&path, bytes).map_err(|e| failed(e.to_string()))?;
    }
    Ok(())
}

/// Refuses a file of `files` that is missing under `root` or differs from its fresh render, and a file no icon makes.
fn compare(root: &Path, config: &IconsConfig, files: &[Made]) -> Result<(), IconError> {
    let wrong = |file: &Made| match std::fs::read(place(root, file)) {
        Ok(bytes) if file.holds(&bytes, config.tolerance) => None,
        Ok(_) => Some(format!("{}: differs from its drawing", file.rel)),
        Err(e) => Some(format!("{}: {e}", file.rel)),
    };
    let stale = files.iter().filter_map(wrong).collect();
    refuse(stale, extra::find(root, config, files)?)
}

/// Fails when any file is `stale` or `extra`.
fn refuse(stale: Vec<String>, extra: Vec<String>) -> Result<(), IconError> {
    if stale.is_empty() && extra.is_empty() {
        Ok(())
    } else {
        Err(IconError::Wrong { stale, extra })
    }
}

/// Where `file` sits under `root`.
fn place(root: &Path, file: &Made) -> PathBuf {
    join_rel(root.to_path_buf(), &file.rel)
}
