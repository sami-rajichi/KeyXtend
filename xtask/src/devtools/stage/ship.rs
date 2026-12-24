//! The builds that ship: in a target folder of their own, with the flags that keep the building PC out of them, so a
//! plain `cargo build` stays as it is.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::private::Private;
use super::{StageConfig, StageError};
use crate::devtools::DevError;

/// Cargo's arguments that build one package in release with the locked dependencies.
const BUILD: [&str; 4] = ["build", "--release", "--locked", "--package"];
/// Cargo's output folder for release builds.
const RELEASE_DIR: &str = "release";
/// Cargo's flags for another target folder and for one more setting.
const TARGET_DIR: &str = "--target-dir";
const CONFIG: &str = "--config";
/// The setting that adds rustc's flags to the project's own on every system.
const RUST_FLAGS: &str = "target.'cfg(all())'.rustflags";
/// The variables cargo would take rustc's flags from in place of every setting.
const OUTSIDE: [&str; 2] = ["CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS"];

/// How a shipped package is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ship {
    /// The builds' own target folder.
    dir: PathBuf,
    /// cargo's setting with rustc's flags.
    rust: String,
    /// The variables of the C and C++ flags, each with the flags after any the environment holds.
    cpp: Vec<(String, String)>,
}

impl Ship {
    /// The build in `target`'s own folder for shipped programs, with the flags that name no folder of `private`.
    pub(crate) fn new(
        config: &StageConfig,
        target: &Path,
        private: &Private,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, DevError> {
        let table = config.private.cpp.get(std::env::consts::OS);
        let table = table.ok_or(StageError::NoTable)?;
        let cpp = private.cpp_flags(table);
        let after = |key: &String| match env(key) {
            Some(set) if !set.trim().is_empty() => (key.clone(), format!("{set} {cpp}")),
            _ => (key.clone(), cpp.clone()),
        };
        let flags = private.rust_flags().into_iter().map(toml::Value::String);
        Ok(Self {
            dir: target.join(&config.private.build_dir),
            rust: format!("{RUST_FLAGS}={}", toml::Value::Array(flags.collect())),
            cpp: table.vars.iter().map(after).collect(),
        })
    }

    /// The folder the built programs are in.
    pub(crate) fn release(&self) -> PathBuf {
        self.dir.join(RELEASE_DIR)
    }

    /// Builds `package` with the `extra` arguments, alone so no other package changes its features, showing cargo's
    /// progress.
    pub(crate) fn build(&self, package: &str, extra: &[String]) -> Result<(), DevError> {
        let step = format!("{} {package} {}", BUILD.join(" "), extra.join(" "));
        let status = self.command(package, extra).status();
        let status = status.map_err(|e| DevError::Spawn {
            program: step.clone(),
            reason: e.to_string(),
        })?;
        if status.success() {
            return Ok(());
        }
        let detail = status.to_string();
        Err(DevError::Failed { step, detail })
    }

    /// The cargo command that builds `package` with the `extra` arguments.
    fn command(&self, package: &str, extra: &[String]) -> Command {
        let mut cmd = crate::cargo::command();
        cmd.args(BUILD).arg(package);
        cmd.arg(TARGET_DIR).arg(&self.dir);
        cmd.args([CONFIG, &self.rust]).args(extra);
        for key in OUTSIDE {
            cmd.env_remove(key);
        }
        cmd.envs(self.cpp.iter().map(|(key, flags)| (key, flags)));
        cmd
    }
}

#[cfg(test)]
mod tests;
