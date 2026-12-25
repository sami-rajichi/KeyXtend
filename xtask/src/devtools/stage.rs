//! `cargo xtask stage`: builds the app, and where they ship the worker and the setup helper, in release and stages them
//! with only the Qt files the app loads, as this system's table (`os.rs`) lays them out, the speech engine's parts, the
//! voice files and the word packs where they ship, then checks the stage.

mod case;
mod check;
mod config;
mod desktop;
mod elf;
mod engine;
mod error;
mod leak;
mod notices;
mod os;
mod pe;
mod private;
mod qt;
mod report;
mod runtime;
mod setup;
mod ship;
mod system;
mod voice;
mod walk;
mod words;
mod worker;
mod xcb;

pub(crate) use self::check::refuse_gate_exe;
pub(crate) use self::config::StageConfig;
pub(crate) use self::error::StageError;
pub(crate) use self::os::{Format, Host, OsStage};
#[cfg(test)]
pub(crate) use self::{os::WorkerPart, pe::bare_image};

use std::path::{Path, PathBuf};

use self::case::Case;
use self::private::{Private, short_name};
use self::qt::QtDirs;
use self::ship::Ship;
use self::words::Words;
use super::config::DevSetup;
use super::{DevError, own, paths, uiaccess};
use crate::icons;
use crate::licences::Held;
use crate::workspace::{self, LoadError};

/// The section name under `workspace.metadata`.
const SECTION: &str = "stage";

/// One staged file: where it comes from, and its path inside the stage.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Copy {
    /// The source file.
    pub from: PathBuf,
    /// Its path, relative to the stage.
    pub to: PathBuf,
}

/// Every file the stage holds: the programs that ship, from the `release` folder, then Qt's libraries, plugins and QML
/// files.
pub(crate) fn plan(
    config: &StageConfig,
    qt: &QtDirs,
    release: &Path,
) -> Result<Vec<Copy>, DevError> {
    let os = config.os()?;
    let mut files = programs(config, os, release);
    files.extend(os.qt_files(qt, &config.qml_dir));
    Ok(files)
}

/// The program, and the worker and the setup helper where they ship, from the `release` folder.
fn programs(config: &StageConfig, os: &OsStage, release: &Path) -> Vec<Copy> {
    let worker = os.worker.ships().then(|| config.worker_program());
    let setup = os.setup.as_ref().map(setup::Setup::program);
    let built = std::iter::once(config.program()).chain(worker).chain(setup);
    let built = built.map(|exe| Copy {
        from: release.join(&exe),
        to: os.bin().join(exe),
    });
    built.collect()
}

/// The stage-relative path of every file `plan`, the desktop, the engine and the voice files stage; the check refuses
/// any other file outside the packs folder.
pub(crate) fn planned(config: &StageConfig) -> Result<Vec<PathBuf>, DevError> {
    let (unread, none) = (QtDirs::default(), Path::new(""));
    let mut files = plan(config, &unread, none)?;
    let os = config.os()?;
    files.extend(os.desktop.iter().flat_map(|d| d.plan(none)));
    files.extend(runtime_files(os, none));
    files.extend(xcb_files(os, none));
    files.extend(notices::plan(config)?);
    if let Some(engine) = os.speaking() {
        files.extend(engine::plan(engine, none, &os.bin()));
        files.extend(voice::plan(&config.voice, none, &os.bin()));
    }
    Ok(files.into_iter().map(|c| c.to).collect())
}

/// Copies each file into `stage`, which `own::begin` emptied; a missing source is named.
pub(crate) fn copy(stage: &Path, files: &[Copy]) -> Result<(), DevError> {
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

/// Empties `stage`, if it is one these tools made, and copies `files` into it, then runs `inspect` on it; on any
/// failure the stage is removed, so it never looks ready to install.
pub(crate) fn fill<T>(
    stage: &Path,
    files: &[Copy],
    inspect: impl FnOnce(&Path) -> Result<T, DevError>,
) -> Result<T, DevError> {
    own::begin(stage, files.iter().map(|f| &f.to))?;
    copy(stage, files)
        .and_then(|()| inspect(stage))
        .map_err(|err| discard(stage, err))
}

/// Removes `stage` after `err`; says so, or why it stayed.
fn discard(stage: &Path, err: DevError) -> DevError {
    match own::clear(stage) {
        Err(e) => DevError::Io(format!("{err}; {} stayed: {e}", paths::text(stage))),
        Ok(()) => DevError::StageRemoved(Box::new(err)),
    }
}

/// Runs the stage check on the app folder `folder`, reading real programs in the table's format and its system folder
/// and measuring the download at the words build's level, checks that its program is fresh and that no file of ours
/// names this PC, and the worker, the setup helper, the engine's floor part and the voice files where they ship, then
/// holds its installed size to the install's limit, and checks its packs where they ship and every notice.
pub(crate) fn verify(
    setup: &DevSetup,
    config: &StageConfig,
    folder: &Path,
    env: impl Fn(&str) -> Option<String>,
) -> Result<check::Summary, DevError> {
    let os = config.os()?;
    let system = match &os.system_dir {
        Some(dir) => Some(paths::join_rel(setup.windows(&env)?, dir)),
        None => None,
    };
    let in_system = |lib: &str| system.as_ref().is_some_and(|s| s.join(lib).is_file());
    let read = |path: &Path| os.format.read(path);
    let summary = check::check_links(folder, config, level()?, read, in_system)?;
    fresh(folder, config)?;
    if let Some(xcb) = &os.xcb {
        xcb.check(folder, &os.lib_dir())?;
    }
    let private = Private::find(setup, config, env, |f| short_name(&config.private, f))?;
    leak::refuse(folder, &others(config, os), &built(config, os), &private)?;
    if os.worker.ships() {
        worker::check(&folder.join(os.bin()), config)?;
    }
    setup::check(&folder.join(os.bin()), config, os)?;
    if let Some(engine) = os.speaking() {
        let bin = folder.join(os.bin());
        engine::check(&bin, engine)?;
        voice::check(&bin, &config.voice)?;
    }
    paths::fits(summary.size.bytes, setup.config.install_max_mb)?;
    if os.words {
        words::check(&folder.join(os.bin()), &Words::load(&setup.root)?.credits)?;
    }
    notices::check(folder, config)?;
    Ok(summary)
}

/// Refuses any file under `folder`, all made on this PC, that names it.
pub(crate) fn unnamed(
    setup: &DevSetup,
    config: &StageConfig,
    folder: &Path,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(), DevError> {
    let private = Private::find(setup, config, env, |f| short_name(&config.private, f))?;
    leak::refuse(folder, &[], &paths::files(folder)?, &private)
}

/// The copies of the compiler's runtime, where it ships, from the folder `from`.
fn runtime_files(os: &OsStage, from: &Path) -> Vec<Copy> {
    let runtime = os.runtime.iter();
    runtime.flat_map(|r| r.plan(from, &os.bin())).collect()
}

/// The copies of X11's helper libraries, where they ship, from the folder `from`.
fn xcb_files(os: &OsStage, from: &Path) -> Vec<Copy> {
    let xcb = os.xcb.iter();
    xcb.flat_map(|x| x.plan(from, &os.lib_dir())).collect()
}

/// The staged files the stage builds, by their path in it: the programs and the engine's parts.
fn built(config: &StageConfig, os: &OsStage) -> Vec<PathBuf> {
    let none = Path::new("");
    let mut files = programs(config, os, none);
    let engine = os.speaking().into_iter();
    files.extend(engine.flat_map(|e| engine::plan(e, none, &os.bin())));
    files.into_iter().map(|c| c.to).collect()
}

/// The staged files others built, by their path in the stage: Qt's, the compiler's runtime and X11's helper libraries.
fn others(config: &StageConfig, os: &OsStage) -> Vec<PathBuf> {
    let mut files = os.qt_files(&QtDirs::default(), &config.qml_dir);
    files.extend(runtime_files(os, Path::new("")));
    files.extend(xcb_files(os, Path::new("")));
    files.into_iter().map(|c| c.to).collect()
}

/// Fails unless the program of the stage `folder` asks for no uiAccess, pins its folders and takes the switch, as an
/// installer needs it. Only a Windows program has a manifest.
pub(crate) fn fresh(folder: &Path, config: &StageConfig) -> Result<(), DevError> {
    let os = config.os()?;
    if os.format != Format::Pe {
        return Ok(());
    }
    uiaccess::ready(&folder.join(os.bin()).join(config.program()))
}

/// The deflate level every download budget is measured at, from the words manifest.
fn level() -> Result<u32, DevError> {
    crate::words::download_level().map_err(|e| DevError::Config(e.to_string()))
}

/// Loads and validates the stage settings from `cargo metadata` JSON.
pub(crate) fn load(json: &str) -> Result<StageConfig, LoadError> {
    let (_, mut config): (PathBuf, StageConfig) = workspace::root_and_section(json, SECTION)?;
    if let Some(desktop) = &mut config.linux.desktop {
        desktop.theme = icons::theme(json)?;
    }
    config.validate().map_err(workspace::config_error)?;
    Ok(config)
}

/// The process environment.
fn env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// Gathers the notices of everything the stage ships, and gives their folder.
pub(crate) fn notices() -> Result<PathBuf, DevError> {
    let files = Case::here()?.notices()?;
    let folder = files.first().and_then(|c| c.from.parent());
    Ok(folder.unwrap_or(Path::new("")).to_path_buf())
}

/// Everything by others that this system's stage ships, and the target its programs are built for.
pub(crate) fn told() -> Result<(Held, String), DevError> {
    let case = Case::here()?;
    notices::told(&case.setup, &case.config, &case.qt, &case.metadata)
}

/// Runs `cargo xtask stage`: builds the app, and where they ship the worker with its stage features and the setup
/// helper, stages them in `<out_dir>/<app>`, checks the stage and reports its size.
pub(crate) fn run() -> Result<(), DevError> {
    let case = Case::here()?;
    let (setup, config, os) = (&case.setup, &case.config, case.config.os()?);
    let stage = setup.path(&config.out_dir).join(&config.app);
    // Said before the long builds, not after them.
    own::check(&stage)?;
    let beside = case.beside()?;
    let private = Private::find(setup, config, env, |f| short_name(&config.private, f))?;
    let ship = Ship::new(config, &setup.target, &private, env)?;
    ship.build(&config.app, &[])?;
    if os.worker.ships() {
        ship.build(&config.worker, &worker::build_args(os))?;
    }
    if let Some(helper) = &os.setup {
        ship.build(&helper.package, &[])?;
    }
    let mut files = plan(config, &case.qt, &ship.release())?;
    if let Some(engine) = os.speaking() {
        files.extend(engine::plan(engine, &ship.release(), &os.bin()));
    }
    files.extend(beside);
    let summary = fill(&stage, &files, |s| verify(setup, config, s, env))?;
    report::print(setup, &stage, config, &summary)
}

#[cfg(test)]
mod tests;
