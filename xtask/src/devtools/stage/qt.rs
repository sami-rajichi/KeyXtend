//! Qt's folders, asked of the qmake the environment names, so the stage takes the Qt the app was built with; a stage
//! that mirrors Qt's layout must put each folder where Qt's own sits under its prefix.

use std::path::PathBuf;

use super::os::OsStage;
use super::{StageConfig, StageError};
use crate::devtools::{DevError, paths, ps};

/// qmake's flag that prints its settings, one `KEY:value` per line.
const QUERY: &str = "-query";
/// Separator between a key and its value in that output.
const SEP: char = ':';
/// qmake's key for Qt's version.
const VERSION: &str = "QT_VERSION";
/// qmake's keys for Qt's prefix, plugins and QML modules; the libraries' key is the system table's `libs_from`.
const PREFIX: &str = "QT_INSTALL_PREFIX";
const PLUGINS: &str = "QT_INSTALL_PLUGINS";
const QML: &str = "QT_INSTALL_QML";

/// Qt's version and the folders that the stage copies from.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct QtDirs {
    /// Qt's version, as qmake reports it.
    pub version: String,
    /// The folder Qt finds the others under.
    pub prefix: PathBuf,
    /// Qt's libraries.
    pub libs: PathBuf,
    /// Qt's plugins, one subfolder per type.
    pub plugins: PathBuf,
    /// Qt's QML modules.
    pub qml: PathBuf,
}

/// Qt's version and folders from qmake's query output, the libraries' from key `libs`; each folder must be absolute.
pub(crate) fn parse(text: &str, libs: &str) -> Result<QtDirs, DevError> {
    let missing = |key: &str| DevError::Failed {
        step: QUERY.to_string(),
        detail: format!("no value for {key}"),
    };
    let value = |key: &str| {
        text.lines()
            .filter_map(|line| line.trim().split_once(SEP))
            .find(|(k, v)| *k == key && !v.is_empty())
            .map(|(_, v)| v.to_string())
            .ok_or_else(|| missing(key))
    };
    let dir = |key: &str| {
        let path = PathBuf::from(value(key)?);
        path.is_absolute()
            .then_some(path)
            .ok_or_else(|| missing(key))
    };
    Ok(QtDirs {
        version: value(VERSION)?,
        prefix: dir(PREFIX)?,
        libs: dir(libs)?,
        plugins: dir(PLUGINS)?,
        qml: dir(QML)?,
    })
}

/// Keeps `dirs` only if they belong to the Qt version `config` names.
pub(crate) fn reviewed(dirs: QtDirs, config: &StageConfig) -> Result<QtDirs, DevError> {
    if dirs.version == config.qt_version {
        Ok(dirs)
    } else {
        Err(StageError::QtVersion {
            found: dirs.version,
            want: config.qt_version.clone(),
        }
        .into())
    }
}

/// Fails when `os` mirrors Qt's layout but puts Qt's libraries, plugins or QML modules (`qml_dir`) anywhere but where
/// `qt`'s own sit under its prefix, from which Qt finds its plugins and modules.
pub(crate) fn mirrored(qt: &QtDirs, os: &OsStage, qml_dir: &str) -> Result<(), DevError> {
    let Some(layout) = &os.layout else {
        return Ok(());
    };
    let pairs = [
        (&qt.libs, layout.lib.as_str()),
        (&qt.plugins, layout.plugins.as_str()),
        (&qt.qml, qml_dir),
    ];
    let differs = |(theirs, ours): &&(&PathBuf, &str)| {
        let want = paths::join_rel(PathBuf::new(), ours);
        theirs.strip_prefix(&qt.prefix).ok() != Some(want.as_path())
    };
    match pairs.iter().find(differs) {
        Some((theirs, ours)) => {
            let (ours, qt) = ((*ours).to_string(), paths::text(theirs));
            Err(StageError::NotMirrored { ours, qt }.into())
        }
        None => Ok(()),
    }
}

/// The qmake that `config.qmake_env` names; it must be an absolute path.
pub(crate) fn qmake(
    config: &StageConfig,
    env: impl Fn(&str) -> Option<String>,
) -> Result<PathBuf, DevError> {
    let key = &config.qmake_env;
    env(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| DevError::MissingEnv(key.clone()))
}

/// Asks the qmake the environment names for Qt's folders, and refuses any Qt but the reviewed one.
pub(crate) fn find(
    config: &StageConfig,
    env: impl Fn(&str) -> Option<String>,
) -> Result<QtDirs, DevError> {
    let libs_from = &config.os()?.libs_from;
    let program = paths::text(&qmake(config, env)?);
    let text = ps::run(&program, &program, &[QUERY.to_string()])?;
    reviewed(parse(&text, libs_from)?, config)
}

#[cfg(test)]
mod tests;
