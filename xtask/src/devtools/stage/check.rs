//! The stage check: no banned plugin, no QML or script source, no gate-only build, the import walk (`walk.rs`: every
//! import found in the stage or the system, the network library imported only by the listed Qt files and the graphics
//! driver only by the card part, no library that nothing imports), no file off the list, and the download budget: the
//! files deflated, a conservative stand-in for the installer's LZMA2, within `max_mb`. The packs folder is the words
//! check's (`words::check`), the worker's manifest the worker check's (`worker::check`), and the floor part and voice
//! files the engine's and voice checks'.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::engine::Engine;
use super::walk::{self, Links};
use super::{StageConfig, StageError, planned, voice, words};
use crate::devtools::{DevError, paths};

/// What the check found in a stage that passed.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Summary {
    /// Files in the stage.
    pub files: usize,
    /// Their total size.
    pub size: Size,
    /// The packs folder's share of it.
    pub packs: Size,
    /// The speech engine's parts' share of it.
    pub engine: Size,
    /// The voice folder's share of it.
    pub voice: Size,
}

/// A size in bytes, as installed and deflated, as the download carries it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Size {
    /// As installed.
    pub bytes: u64,
    /// Deflated.
    pub deflated: u64,
}

impl Size {
    /// The download size in MB, rounded up: the figure the budget counts.
    pub(crate) fn mb(&self) -> u64 {
        paths::mb(self.deflated)
    }

    /// The installed size in MB, rounded up.
    pub(crate) fn raw_mb(&self) -> u64 {
        paths::mb(self.bytes)
    }

    /// Adds `other` to this size.
    fn add(&mut self, other: Self) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.deflated = self.deflated.saturating_add(other.deflated);
    }
}

/// Checks `stage` as `check_links` does, with `read` giving only a file's imported library names, as the tests' fake
/// stages do.
#[cfg(test)]
pub(crate) fn check(
    stage: &Path,
    config: &StageConfig,
    level: u32,
    read: impl Fn(&Path) -> Result<Vec<String>, DevError>,
    in_system: impl Fn(&str) -> bool,
) -> Result<Summary, DevError> {
    check_links(
        stage,
        config,
        level,
        |p| read(p).map(Links::from),
        in_system,
    )
}

/// Checks `stage`, measuring its download deflated at `level`; `read` gives what a file asks its loader for, and
/// `in_system` says whether the system folder, where the table names one, has a library.
pub(crate) fn check_links(
    stage: &Path,
    config: &StageConfig,
    level: u32,
    read: impl Fn(&Path) -> Result<Links, DevError>,
    in_system: impl Fn(&str) -> bool,
) -> Result<Summary, DevError> {
    let (os, files) = (config.os()?, paths::files(stage)?);
    refuse_banned(&files, &config.banned)?;
    refuse_source(&files, &config.banned_ext)?;
    let program = os.bin().join(config.program());
    if !files.contains(&program) {
        return Err(StageError::NoExe(paths::text(stage)).into());
    }
    refuse_gate_exe(&stage.join(&program), &program, &config.gate_flags())?;
    walk::walk(stage, &files, config, read, in_system)?;
    let bin = os.bin();
    let packs = os.words.then_some(bin.as_path());
    refuse_unplanned(&files, &planned(config)?, packs)?;
    let summary = measure(stage, &files, level, config)?;
    if summary.size.mb() > config.max_mb {
        let (mb, max) = (summary.size.mb(), config.max_mb);
        return Err(StageError::OverBudget { mb, max }.into());
    }
    Ok(summary)
}

/// The count and size of the stage-relative `files` in `stage`, each read once and deflated at `level`, with the
/// shares of the packs, the engine's parts and the voice files.
fn measure(
    stage: &Path,
    files: &[PathBuf],
    level: u32,
    config: &StageConfig,
) -> Result<Summary, DevError> {
    let mut summary = Summary {
        files: files.len(),
        ..Summary::default()
    };
    let (bin, total) = (config.os()?.bin(), |n: usize| {
        u64::try_from(n).unwrap_or(u64::MAX)
    });
    let engine = config.os()?.speaking().into_iter().flat_map(Engine::parts);
    let parts: BTreeSet<String> = engine.map(|p| path_key(&bin.join(p))).collect();
    for file in files {
        let path = stage.join(file);
        let read = std::fs::read(&path)
            .map_err(|e| DevError::Io(format!("{}: {e}", paths::text(&path))))?;
        let deflated = crate::deflate::deflated(&read, level)?;
        let one = Size {
            bytes: total(read.len()),
            deflated: total(deflated),
        };
        summary.size.add(one);
        if let Some(share) = share(&mut summary, file, &bin, &parts) {
            share.add(one);
        }
    }
    Ok(summary)
}

/// The share of `summary` the stage-relative `file` counts in, if any; the packs, the voice folder and `parts`, the
/// engine's by their key, lie in the programs' folder `bin`.
fn share<'a>(
    summary: &'a mut Summary,
    file: &Path,
    bin: &Path,
    parts: &BTreeSet<String>,
) -> Option<&'a mut Size> {
    if words::inside(file, bin) {
        Some(&mut summary.packs)
    } else if voice::inside(file, bin) {
        Some(&mut summary.voice)
    } else if parts.contains(&path_key(file)) {
        Some(&mut summary.engine)
    } else {
        None
    }
}

/// Fails on the first file with a `banned` folder anywhere in its path, in any letter case.
fn refuse_banned(files: &[PathBuf], banned: &[String]) -> Result<(), DevError> {
    let is_banned = |part: &std::ffi::OsStr| {
        let part = part.to_string_lossy();
        banned.iter().any(|b| b.eq_ignore_ascii_case(&part))
    };
    let found = files
        .iter()
        .find(|f| f.parent().is_some_and(|dir| dir.iter().any(is_banned)));
    found.map_or(Ok(()), |f| Err(StageError::Banned(paths::text(f)).into()))
}

/// Fails on the first file with one of the `banned` extensions, in any letter case, listed or not: QML or a script Qt
/// would compile and run from the disk.
fn refuse_source(files: &[PathBuf], banned: &[String]) -> Result<(), DevError> {
    let is_banned = |f: &&PathBuf| {
        let ext = f.extension().map(|e| e.to_string_lossy());
        ext.is_some_and(|ext| banned.iter().any(|b| b.eq_ignore_ascii_case(&ext)))
    };
    let found = files.iter().find(is_banned);
    found.map_or(Ok(()), |f| Err(StageError::Source(paths::text(f)).into()))
}

/// Reads the program at `path` and fails, naming it `exe`, when it holds any of the gate-only `flags`.
pub(crate) fn refuse_gate_exe(path: &Path, exe: &Path, flags: &[&str]) -> Result<(), DevError> {
    let bytes = std::fs::read(path)?;
    refuse_gate(&bytes, flags, exe).map_err(DevError::from)
}

/// Fails on the first of the gate-only `flags` that `bytes`, the program `exe`, hold anywhere; an empty flag fails
/// every program.
pub(super) fn refuse_gate(bytes: &[u8], flags: &[&str], exe: &Path) -> Result<(), StageError> {
    let held = |flag: &&str| {
        let flag_bytes = flag.as_bytes();
        flag.is_empty() || bytes.windows(flag_bytes.len()).any(|w| w == flag_bytes)
    };
    match flags.iter().copied().find(held) {
        Some(flag) => {
            let (exe, flag) = (paths::text(exe), flag.to_string());
            Err(StageError::GateFlag { exe, flag })
        }
        None => Ok(()),
    }
}

/// Fails on the first file that is not one of the `planned` paths, in any letter case, so no unlisted file is signed;
/// where the packs ship, in the programs' folder `packs`, the words check looks after their folder.
fn refuse_unplanned(
    files: &[PathBuf],
    planned: &[PathBuf],
    packs: Option<&Path>,
) -> Result<(), DevError> {
    let listed: BTreeSet<String> = planned.iter().map(|p| path_key(p)).collect();
    let packed = |f: &PathBuf| packs.is_some_and(|bin| words::inside(f, bin));
    let mut outside = files.iter().filter(|f| !packed(f));
    let extra = outside.find(|f| !listed.contains(&path_key(f)));
    extra.map_or(
        Ok(()),
        |f| Err(StageError::Unplanned(paths::text(f)).into()),
    )
}

/// The key a stage-relative path is matched by: its parts in lower case, joined the same way on every system.
pub(super) fn path_key(path: &Path) -> String {
    joined(path, key)
}

/// `path`'s parts, each by `key`, joined the same way on every system.
pub(super) fn joined(path: &Path, key: impl Fn(&str) -> String) -> String {
    let parts: Vec<String> = path.iter().map(|p| key(&p.to_string_lossy())).collect();
    parts.join("/")
}

/// The key the Windows loader matches a library name by: its lower-case text.
pub(super) fn key(name: &str) -> String {
    name.to_lowercase()
}

#[cfg(test)]
mod tests;
