//! The notices in the stage: gathered into a folder of their own, staged in the one beside the program, and refused
//! when one is missing or a staged file has none.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::check::{joined, path_key};
use super::os::OsStage;
use super::qt::QtDirs;
use super::{Copy, StageConfig, StageError, env, worker};
use crate::devtools::config::DevSetup;
use crate::devtools::{DevError, own, paths, ps};
use crate::licences::{Held, Source, TREE, Table, Tree, Versions, gather, held};

/// How Rust's compiler is asked for its own folder.
const RUSTC: &str = "rustc";
const SYSROOT: [&str; 2] = ["--print", "sysroot"];
/// How it is asked about itself, and how the lines start that tell its version and the target it builds for.
const ABOUT: &str = "-vV";
const RELEASE: &str = "release: ";
const HOST: &str = "host: ";

/// The folder of the notices in a stage of `os`.
fn folder(table: &Table, os: &OsStage) -> PathBuf {
    os.bin().join(&table.folder)
}

/// The copies of every notice from the folder `from`.
fn copies(table: &Table, config: &StageConfig, from: &Path) -> Result<Vec<Copy>, DevError> {
    let (to, names) = (folder(table, config.os()?), table.planned(config.system()?));
    let copy = |name: String| Copy {
        from: from.join(&name),
        to: to.join(name),
    };
    Ok(names.into_iter().map(copy).collect())
}

/// The copies of every notice, from a folder not yet known.
pub(crate) fn plan(config: &StageConfig) -> Result<Vec<Copy>, DevError> {
    copies(&Table::load()?, config, Path::new(""))
}

/// Refuses a stage that lacks a notice, holds an empty one, or holds a file no notice accounts for.
pub(crate) fn check(stage: &Path, config: &StageConfig) -> Result<(), DevError> {
    let (table, os, system) = (Table::load()?, config.os()?, config.system()?);
    let refused = |file: &Path| DevError::from(StageError::NoNotice(paths::text(file)));
    let notices: Vec<PathBuf> = plan(config)?.into_iter().map(|c| c.to).collect();
    let empty = |file: &&PathBuf| {
        let text = std::fs::read_to_string(stage.join(file));
        text.map_or(true, |t| t.trim().is_empty())
    };
    if let Some(gone) = notices.iter().find(empty) {
        return Err(refused(gone));
    }
    // Qt's own files stand under its notice; the desktop's files and the notices themselves need none.
    let qt = os.qt_files(&QtDirs::default(), &config.qml_dir);
    let desktop = os.desktop.iter().flat_map(|d| d.plan(Path::new("")));
    let known = qt.into_iter().chain(desktop).map(|c| c.to).chain(notices);
    let known: BTreeSet<String> = known.map(|f| path_key(&f)).collect();
    let bin = os.bin();
    let accounted = |file: &PathBuf| {
        let from_bin = path_key(file.strip_prefix(&bin).unwrap_or(file));
        known.contains(&path_key(file)) || table.covers(system, &from_bin)
    };
    match paths::files(stage)?.iter().find(|f| !accounted(f)) {
        Some(stranger) => Err(refused(stranger)),
        None => Ok(()),
    }
}

/// Qt's staged libraries its own lists must name, by their path in Qt's folder: all but those the table covers.
fn listed(table: &Table, config: &StageConfig, qt: &QtDirs) -> Result<Vec<String>, DevError> {
    let (os, system) = (config.os()?, config.system()?);
    let files = os.qt_files(qt, &config.qml_dir).into_iter();
    let own = files.filter(|c| os.format.is_lib(&c.to) && !table.covers(system, &path_key(&c.to)));
    let inside = |c: Copy| {
        let path = c.from.strip_prefix(&qt.prefix).unwrap_or(&c.from);
        joined(path, ToString::to_string)
    };
    Ok(own.map(inside).collect())
}

/// What the notices are gathered from, for every program this system's stage ships.
fn source<'a>(
    table: &Table,
    setup: &'a DevSetup,
    config: &'a StageConfig,
    qt: &'a QtDirs,
    metadata: &'a str,
) -> Result<Source<'a>, DevError> {
    let os = config.os()?;
    let mut trees = vec![tree(&config.app, &[])?];
    if os.worker.ships() {
        trees.push(tree(&config.worker, &worker::build_args(os))?);
    }
    if let Some(helper) = &os.setup {
        trees.push(tree(&helper.package, &[])?);
    }
    let rust = ps::run(RUSTC, RUSTC, &SYSROOT.map(String::from))?;
    Ok(Source {
        system: config.system()?,
        root: &setup.root,
        rust: PathBuf::from(rust.trim()),
        qt: (&qt.prefix, &qt.version),
        qt_files: listed(table, config, qt)?,
        metadata,
        trees,
    })
}

/// Everything by others that this system's stage ships, and the target its programs are built for.
pub(crate) fn told(
    setup: &DevSetup,
    config: &StageConfig,
    qt: &QtDirs,
    metadata: &str,
) -> Result<(Held, String), DevError> {
    let (table, os) = (Table::load()?, config.os()?);
    let about = ps::run(RUSTC, RUSTC, &[ABOUT.to_string()])?;
    let mut versions = Versions {
        rust: said(&about, RELEASE)?,
        libs: Vec::new(),
    };
    if let Some(runtime) = &os.runtime {
        versions.libs = runtime.versions(env)?;
    }
    let source = source(&table, setup, config, qt, metadata)?;
    Ok((held(&table, &source, &versions)?, said(&about, HOST)?))
}

/// What the compiler's `text` about itself says after `start`.
fn said(text: &str, start: &str) -> Result<String, DevError> {
    let line = text.lines().find_map(|l| l.strip_prefix(start));
    line.map(str::to_owned).ok_or_else(|| DevError::Failed {
        step: RUSTC.to_string(),
        detail: format!("no {start:?} in what it says"),
    })
}

/// Gathers every notice into a folder beside the stage's; the copies lead from there into the stage.
pub(crate) fn make(
    setup: &DevSetup,
    config: &StageConfig,
    qt: &QtDirs,
    metadata: &str,
) -> Result<Vec<Copy>, DevError> {
    let table = Table::load()?;
    let source = source(&table, setup, config, qt, metadata)?;
    let files = gather(&table, &source)?;
    let made = format!("{}-{}", config.app, table.folder);
    let made = setup.path(&config.out_dir).join(made);
    let copies = copies(&table, config, &made)?;
    let names: Vec<PathBuf> = files.iter().map(|(name, _)| PathBuf::from(name)).collect();
    own::begin(&made, names.iter())?;
    std::fs::create_dir_all(&made)?;
    for (name, text) in files {
        std::fs::write(made.join(name), text)?;
    }
    Ok(copies)
}

/// What cargo says the program of `package`, built with the `extra` arguments, holds.
fn tree(package: &str, extra: &[String]) -> Result<Tree, DevError> {
    let mut cmd = crate::cargo::command();
    cmd.args(TREE).arg(package).args(extra);
    let step = format!("{} {package}", TREE.join(" "));
    let output = cmd.output().map_err(|e| DevError::Spawn {
        program: step.clone(),
        reason: e.to_string(),
    })?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let text = ps::outcome(
        &step,
        output.status.code(),
        &text(&output.stdout),
        &text(&output.stderr),
        None,
    )?;
    let package = package.to_owned();
    Ok(Tree { package, text })
}

#[cfg(test)]
mod tests;
