//! `cargo xtask stage`: builds the app, and where it ships the worker, in release and stages them with only the Qt
//! files the app loads, as this system's table (`os.rs`) lays them out, the speech engine's parts, the voice files and
//! the word packs where they ship, then checks the stage.

mod check;
mod config;
mod elf;
mod engine;
mod error;
mod os;
mod pe;
mod qt;
mod voice;
mod walk;
mod words;
mod worker;

pub(crate) use self::check::refuse_gate_exe;
pub(crate) use self::config::StageConfig;
pub(crate) use self::error::StageError;
#[cfg(test)]
pub(crate) use self::os::{Host, WorkerPart};
#[cfg(test)]
pub(crate) use self::pe::bare_image;

use std::path::{Path, PathBuf};

use self::os::OsStage;
use self::qt::QtDirs;
use self::words::Words;
use super::config::DevSetup;
use super::{DevError, paths};
use crate::workspace::{self, LoadError};

/// The section name under `workspace.metadata`.
const SECTION: &str = "stage";
/// Cargo's arguments that build one package in release with the locked dependencies.
const BUILD: [&str; 4] = ["build", "--release", "--locked", "--package"];
/// Cargo's output folder for release builds.
const RELEASE_DIR: &str = "release";

/// One staged file: where it comes from, and its path inside the stage.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Copy {
    /// The source file.
    pub from: PathBuf,
    /// Its path, relative to the stage.
    pub to: PathBuf,
}

/// Every file the stage holds: the program, and the worker where it ships, from the `release` folder, then Qt's
/// libraries, plugins and QML files.
pub(crate) fn plan(
    config: &StageConfig,
    qt: &QtDirs,
    release: &Path,
) -> Result<Vec<Copy>, DevError> {
    let os = config.os()?;
    let worker = os.worker.ships().then(|| config.worker_program());
    let built = std::iter::once(config.program()).chain(worker);
    let built = built.map(|exe| Copy {
        from: release.join(&exe),
        to: os.bin().join(exe),
    });
    Ok(built.chain(os.qt_files(qt, &config.qml_dir)).collect())
}

/// The stage-relative path of every file `plan`, the engine and the voice files stage; the check refuses any other
/// file outside the packs folder.
pub(crate) fn planned(config: &StageConfig) -> Result<Vec<PathBuf>, DevError> {
    let (unread, none) = (QtDirs::default(), Path::new(""));
    let mut files = plan(config, &unread, none)?;
    let os = config.os()?;
    if let Some(engine) = os.speaking() {
        files.extend(engine::plan(engine, none, &os.bin()));
        files.extend(voice::plan(&config.voice, none, &os.bin()));
    }
    Ok(files.into_iter().map(|c| c.to).collect())
}

/// Empties `stage`, then copies each file into it; a missing source is named.
pub(crate) fn copy(stage: &Path, files: &[Copy]) -> Result<(), DevError> {
    if stage.exists() {
        std::fs::remove_dir_all(stage)?;
    }
    for file in files {
        let to = stage.join(&file.to);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&file.from, &to)
            .map_err(|e| DevError::Io(format!("{}: {e}", paths::text(&file.from))))?;
    }
    Ok(())
}

/// Copies `files` into `stage`, then runs `inspect` on it; on any failure the stage is removed, so it never looks
/// ready to install.
pub(crate) fn fill(
    stage: &Path,
    files: &[Copy],
    inspect: impl FnOnce(&Path) -> Result<check::Summary, DevError>,
) -> Result<check::Summary, DevError> {
    copy(stage, files)
        .and_then(|()| inspect(stage))
        .map_err(|err| discard(stage, err))
}

/// Removes `stage` after `err`; says so, or why it stayed.
fn discard(stage: &Path, err: DevError) -> DevError {
    match std::fs::remove_dir_all(stage) {
        Err(e) if stage.exists() => {
            DevError::Io(format!("{err}; {} stayed: {e}", paths::text(stage)))
        }
        _ => DevError::StageRemoved(Box::new(err)),
    }
}

/// Runs the stage check on the app folder `folder`, reading real programs in the table's format and its system folder
/// and measuring the download at the words build's level, checks the worker, the engine's floor part and the voice
/// files where they ship, then holds its installed size to the install's limit and checks its packs where they ship.
pub(crate) fn verify(
    setup: &DevSetup,
    config: &StageConfig,
    folder: &Path,
    env: impl Fn(&str) -> Option<String>,
) -> Result<check::Summary, DevError> {
    let os = config.os()?;
    let system = match &os.system_dir {
        Some(dir) => Some(paths::join_rel(setup.windows(env)?, dir)),
        None => None,
    };
    let in_system = |lib: &str| system.as_ref().is_some_and(|s| s.join(lib).is_file());
    let read = |path: &Path| os.format.read(path);
    let summary = check::check_links(folder, config, level()?, read, in_system)?;
    if os.worker.ships() {
        worker::check(&folder.join(os.bin()), config, &setup.config)?;
    }
    if let Some(engine) = os.speaking() {
        let bin = folder.join(os.bin());
        engine::check(&bin, engine)?;
        voice::check(&bin, &config.voice)?;
    }
    paths::fits(summary.size.bytes, setup.config.install_max_mb)?;
    if os.words {
        words::check(&folder.join(os.bin()), &Words::load(&setup.root)?.credits)?;
    }
    Ok(summary)
}

/// The deflate level every download budget is measured at, from the words manifest.
fn level() -> Result<u32, DevError> {
    crate::words::download_level().map_err(|e| DevError::Config(e.to_string()))
}

/// Loads and validates the stage settings from `cargo metadata` JSON.
pub(crate) fn load(json: &str) -> Result<StageConfig, LoadError> {
    let (_, config): (PathBuf, StageConfig) = workspace::root_and_section(json, SECTION)?;
    config.validate().map_err(workspace::config_error)?;
    Ok(config)
}

/// Builds `package` in release with cargo and the `extra` arguments, alone so no other package changes its features,
/// showing cargo's progress.
fn build(package: &str, extra: &[String]) -> Result<(), DevError> {
    let words = BUILD
        .into_iter()
        .chain([package])
        .chain(extra.iter().map(String::as_str));
    let step = words.collect::<Vec<_>>().join(" ");
    let status = crate::cargo::command()
        .args(BUILD)
        .arg(package)
        .args(extra)
        .status()
        .map_err(|e| DevError::Spawn {
            program: step.clone(),
            reason: e.to_string(),
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(DevError::Failed {
            step,
            detail: status.to_string(),
        })
    }
}

/// Runs `cargo xtask stage`: builds the app, and where it ships the worker with its stage features, stages them in
/// `<out_dir>/<app>`, checks the stage and reports its size.
pub(crate) fn run() -> Result<(), DevError> {
    let json = workspace::metadata_json()?;
    let (setup, config) = (super::config::load(&json)?, load(&json)?);
    let (os, env) = (config.os()?, |key: &str| std::env::var(key).ok());
    let qt = qt::find(&config, env)?;
    qt::mirrored(&qt, os, &config.qml_dir)?;
    let words = if os.words {
        words::plan(&Words::load(&setup.root)?, &os.bin())?
    } else {
        Vec::new()
    };
    build(&config.app, &[])?;
    let release = workspace::target_dir(&json)?.join(RELEASE_DIR);
    let mut files = plan(&config, &qt, &release)?;
    if os.worker.ships() {
        build(&config.worker, &worker::build_args(os))?;
    }
    if let Some(engine) = os.speaking() {
        files.extend(engine::plan(engine, &release, &os.bin()));
        files.extend(voice::plan(&config.voice, &setup.root, &os.bin()));
    }
    files.extend(words);
    let stage = setup.path(&config.out_dir).join(&config.app);
    let summary = fill(&stage, &files, |s| verify(&setup, &config, s, env))?;
    report(&setup, &stage, os, config.max_mb, &summary);
    Ok(())
}

/// Prints where the stage is, its files, its download against the budget `max` beside its installed size, and the
/// shares of the packs, the engine and the voice files where `os` ships them.
fn report(setup: &DevSetup, stage: &Path, os: &OsStage, max: u64, summary: &check::Summary) {
    let rel = stage.strip_prefix(&setup.root).unwrap_or(stage);
    println!("Staged {}: {} files.", paths::text(rel), summary.files);
    let size = summary.size;
    let (mb, installed) = (size.mb(), size.raw_mb());
    println!("Download: {mb} MB deflated of the {max} MB budget; {installed} MB installed.");
    let share = |what: &str, part: check::Size| {
        let (part_mb, part_installed) = (part.mb(), part.raw_mb());
        println!("{what}: {part_mb} MB deflated of it, {part_installed} MB installed.");
    };
    if os.words {
        share("Word packs", summary.packs);
    }
    if os.worker.speaks() {
        share("Speech engine", summary.engine);
        share("Voice files", summary.voice);
    }
}

#[cfg(test)]
mod tests;
