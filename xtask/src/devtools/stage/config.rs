//! The stage's settings from `[workspace.metadata.stage]`, and the checks that keep them plain and complete: the keys
//! every system shares here, each system's files and loader rules in its own table (`os.rs`).

use serde::Deserialize;

use super::StageError;
use super::engine::Engine;
use super::os::{Host, OsStage};
use super::private::PrivateConfig;
use super::voice::Voice;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths;

/// Settings for `cargo xtask stage`, from `[workspace.metadata.stage]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StageConfig {
    /// The app package built in release; its program has the same name.
    pub app: String,
    /// The media worker package built in release and staged beside the app; its program has the same name.
    pub worker: String,
    /// Folder, under the workspace root, holding the stage.
    pub out_dir: String,
    /// The download budget, in MB: the staged files deflated.
    pub max_mb: u64,
    /// Env var naming Qt's qmake.
    pub qmake_env: String,
    /// The only Qt version the stage takes.
    pub qt_version: String,
    /// Folder, under the stage, that holds Qt's QML modules.
    pub qml_dir: String,
    /// Folder names the stage must never hold.
    pub banned: Vec<String>,
    /// Extensions of the files the stage must never hold: QML and script source, which Qt would compile and run.
    pub banned_ext: Vec<String>,
    /// The gate-only build's flag; the check refuses a program that holds its text.
    pub gate_flag: String,
    /// The worker's gate-only feature; the check refuses a program holding the sound flag only it takes.
    pub worker_gate: Gate,
    /// The voice files, staged in the platform's folder beside the worker (ADR-0044).
    pub voice: Voice,
    /// The building PC's folders, which no shipped file may name.
    pub private: PrivateConfig,
    /// Windows' files and loader rules.
    pub windows: OsStage,
    /// Linux's files and loader rules.
    pub linux: OsStage,
    /// The system whose table the stage runs with: the one xtask is built for, unless a test picks another; none
    /// where no table exists.
    #[serde(skip, default = "Host::here")]
    pub host: Option<Host>,
}

/// A gate-only feature; its flag is kx-ipc's `SOUND_FLAG`, so it is written once.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gate {
    /// The feature, which no staged build turns on.
    pub feature: String,
}

impl StageConfig {
    /// Rejects a zero cap, empty lists, names or paths that are not plain, a worker built with its gate, and a bad
    /// system table, engine or voice section.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        if self.max_mb == 0 {
            return Err(ConfigError::ZeroValue("max_mb"));
        }
        let texts = [
            ("qmake_env", &self.qmake_env),
            ("qt_version", &self.qt_version),
            ("gate_flag", &self.gate_flag),
        ];
        first_failing(&texts, |v| !v.trim().is_empty(), ConfigError::EmptyValue)?;
        let names = [
            ("app", &self.app),
            ("worker", &self.worker),
            ("qml_dir", &self.qml_dir),
        ];
        first_failing(&names, paths::is_plain_name, ConfigError::NotPlain)?;
        let rel = [("out_dir", &self.out_dir)];
        first_failing(&rel, paths::is_relative_plain, ConfigError::NotRelative)?;
        each(
            "banned",
            &self.banned,
            paths::is_plain_name,
            ConfigError::NotPlain,
        )?;
        each(
            "banned_ext",
            &self.banned_ext,
            paths::is_plain_name,
            ConfigError::NotPlain,
        )?;
        self.private.validate()?;
        self.windows.validate()?;
        self.linux.validate()?;
        self.check_worker()?;
        self.voice.validate()
    }

    /// The gate's feature must be named, and no system's engine may build the worker with it.
    fn check_worker(&self) -> Result<(), ConfigError> {
        const GATE: &str = "worker_gate";
        let gate = [(GATE, &self.worker_gate.feature)];
        first_failing(&gate, |v| !v.trim().is_empty(), ConfigError::EmptyValue)?;
        let engines = [&self.windows, &self.linux].map(|os| os.engine.as_ref());
        let gated = |e: &Engine| e.features.contains(&self.worker_gate.feature);
        if engines.into_iter().flatten().any(gated) {
            return Err(ConfigError::Same("features", GATE));
        }
        Ok(())
    }

    /// The table of the system the stage runs for, or `NoTable` for a system without one.
    pub(crate) fn os(&self) -> Result<&OsStage, StageError> {
        match self.host {
            Some(Host::Windows) => Ok(&self.windows),
            Some(Host::Linux) => Ok(&self.linux),
            None => Err(StageError::NoTable),
        }
    }

    /// The name of the system the stage runs for, or `NoTable` for one without a table.
    pub(crate) fn system(&self) -> Result<&'static str, StageError> {
        self.host.map(Host::name).ok_or(StageError::NoTable)
    }

    /// Every gate-only flag no staged or signed program may hold: the app's own, and the sound flag its voice gate
    /// build passes the gate worker, which takes it too.
    pub(crate) fn gate_flags(&self) -> [&str; 2] {
        [self.gate_flag.as_str(), kx_ipc::SOUND_FLAG]
    }

    /// The app's program file name.
    pub(crate) fn program(&self) -> String {
        exe(&self.app)
    }

    /// The media worker's program file name.
    pub(crate) fn worker_program(&self) -> String {
        exe(&self.worker)
    }
}

/// The program file name of package `name`.
pub(super) fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// Fails on an empty `list`, or with `error` on its first value that fails `ok`.
pub(super) fn each(
    name: &'static str,
    list: &[String],
    ok: impl Fn(&str) -> bool,
    error: impl Fn(&'static str) -> ConfigError,
) -> Result<(), ConfigError> {
    if list.is_empty() {
        return Err(ConfigError::EmptyList(name));
    }
    if list.iter().any(|v| !ok(v)) {
        Err(error(name))
    } else {
        Ok(())
    }
}
