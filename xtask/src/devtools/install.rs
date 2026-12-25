//! `cargo xtask dev-install`: installs a signed copy of a test build (`signed.rs`) into Program Files, starts it at
//! sign-in and adds its Start-menu shortcut.

use std::path::{Path, PathBuf};

use super::cert::{CertStore, ScriptStore};
use super::config::{self, DevSetup, DevToolsConfig};
use super::stage;
use super::{DevError, admin, own, paths, shortcut, signed, signin};
use crate::workspace;

/// Accepts `name` only if it is one plain folder name.
pub(crate) fn plain(name: &str) -> Result<String, DevError> {
    if paths::is_plain_name(name) {
        Ok(name.to_string())
    } else {
        Err(DevError::BadName(name.to_string()))
    }
}

/// The install name for a build folder: its last path component.
pub(crate) fn install_name(folder: &Path) -> Result<String, DevError> {
    let last = folder.file_name().and_then(|n| n.to_str());
    last.ok_or_else(|| DevError::BadName(paths::text(folder)))
        .and_then(plain)
}

/// The install target: `<secure root>\<install dir>\<name>`.
pub(crate) fn target_dir(root: &Path, config: &DevToolsConfig, name: &str) -> PathBuf {
    root.join(&config.install_dir).join(name)
}

/// Refuses a build folder that overlaps the target, holds a link, or is larger than `max_mb`.
pub(crate) fn check_source(source: &Path, target: &Path, max_mb: u64) -> Result<(), DevError> {
    if paths::overlaps(source, target) {
        return Err(DevError::Overlap(paths::text(source)));
    }
    paths::fits(paths::folder_size(source)?, max_mb)
}

/// True if `folder` holds the app's `program` directly, so its install gets the shortcut.
pub(crate) fn holds_app(folder: &Path, program: &str) -> bool {
    folder.join(program).is_file()
}

/// Runs the stage check on `source` when it holds the app, so a refused stage, or one holding a file off its list, is
/// never signed.
pub(crate) fn vet(
    source: &Path,
    setup: &DevSetup,
    stage: &stage::StageConfig,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(), DevError> {
    if holds_app(source, &stage.program()) {
        stage::verify(setup, stage, source, env)?;
    }
    Ok(())
}

/// Refuses any of `programs` that holds one of the gate-only `flags`, so no gate build is ever signed.
pub(crate) fn refuse_gate_builds(programs: &[PathBuf], flags: &[&str]) -> Result<(), DevError> {
    programs
        .iter()
        .try_for_each(|exe| stage::refuse_gate_exe(exe, exe, flags))
}

/// The shortcut `source`'s install gets, worked out before anything changes; none when it does not hold the app.
pub(crate) fn link_for(
    source: &Path,
    program: &str,
    config: &DevToolsConfig,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Option<PathBuf>, DevError> {
    if holds_app(source, program) {
        shortcut::link(config, env).map(Some)
    } else {
        Ok(None)
    }
}

/// The thumbprint of the test certificate, or a hint to run `dev-cert` first.
fn require_cert(setup: &DevSetup) -> Result<String, DevError> {
    ScriptStore { setup }.find()?.ok_or(DevError::NoCert)
}

/// The settings, the stage settings and the install target for `name`.
fn prepare(name: &str) -> Result<(DevSetup, stage::StageConfig, PathBuf), DevError> {
    let json = workspace::metadata_json()?;
    let (setup, stage) = (config::load(&json)?, stage::load(&json)?);
    let root = setup.config.install_root(env)?;
    let target = target_dir(&root, &setup.config, name);
    std::fs::create_dir_all(setup.out(""))?;
    Ok((setup, stage, target))
}

/// The process environment.
fn env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// Runs `cargo xtask dev-install <folder>`: signs a copy of the folder, with the app's uiAccess on, and installs that
/// with the app's start at sign-in, then adds its shortcut. The folder itself is only read.
pub(crate) fn run(folder: &str) -> Result<(), DevError> {
    let source = paths::normalize(&std::path::absolute(folder)?);
    if !source.is_dir() {
        return Err(DevError::NotAFolder(folder.to_string()));
    }
    let (setup, stage, target) = prepare(&install_name(&source)?)?;
    check_source(&source, &target, setup.config.install_max_mb)?;
    vet(&source, &setup, &stage, env)?;
    let program = stage.program();
    let link = link_for(&source, &program, &setup.config, env)?;
    refuse_gate_builds(&signed::exes(&source)?, &stage.gate_flags())?;
    let copy = signed::copy_of(&setup, &source, &program, &require_cert(&setup)?)?;
    let mut params = admin::build_params(&setup.config, Some(&copy), &target);
    let app = link.is_some().then(|| target.join(&program));
    params.extend(signin::params(app.as_deref())?);
    let (done, gone) = (admin::run(&setup, params), own::clear(&copy));
    done?;
    println!("Installed to {}.", paths::text(&target));
    if let Some(link) = link {
        shortcut::add(&setup, &link, &target.join(&program))?;
        println!("Start-menu shortcut: {}.", paths::text(&link));
        println!("It starts at sign-in; the switch is in its Settings.");
    }
    gone
}

/// Runs `cargo xtask dev-install --remove <name>`: deletes that install and its start at sign-in, with no prompt if
/// both are absent, then its shortcut, whose path is worked out first.
pub(crate) fn remove(name: &str) -> Result<(), DevError> {
    let (setup, stage, target) = prepare(&plain(name)?)?;
    let program = stage.program();
    let link = shortcut::link(&setup.config, env)?;
    let there = target.exists();
    if there || admin::starts(&setup, &target)? {
        let mut params = admin::build_params(&setup.config, None, &target);
        params.extend(signin::params(None)?);
        admin::run(&setup, params)?;
    }
    if there {
        println!("Removed {}.", paths::text(&target));
    } else {
        println!(
            "{} is not installed, and starts no more at sign-in.",
            paths::text(&target)
        );
    }
    if shortcut::remove(&setup, &link, &target.join(&program))? {
        println!("Removed its Start-menu shortcut.");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
