//! The one terminal command's settings (`[workspace.metadata.dist.linux.install]`, ADR-0112) and their checks.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::VERSION;
use super::linux::ARCH;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths::{is_plain_name, is_relative_plain};

/// What stands in the website's command for the script's address, the seconds it may take, the program's name, and the
/// sentence of a download that failed.
const SCRIPT: &str = "{script}";
const STALL: &str = "{stall}";
const APP: &str = "{app}";
const FAILED: &str = "{failed}";

/// The script, its texts, and the archive it brings where no package fits.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Install {
    /// The script's template, its parts, and its texts, under the workspace root.
    pub script: String,
    pub parts: Vec<String>,
    pub texts: String,
    /// What a person copies from the website, with `{script}`, `{stall}`, `{app}` and `{failed}`.
    pub command: String,
    /// The archive's name, with `{product}`, `{version}` and `{arch}`, and its processors in the kernel's word.
    pub folder: String,
    pub arch: String,
    /// The program that presses the archive, with its switches.
    pub press: String,
    /// The folders in the person's home that stand for the system's root and for its commands.
    pub home: String,
    pub commands: String,
    /// The seconds apt waits for another install, a download may stand still, and a running copy may still hold a file.
    pub wait_s: u32,
    pub stall_s: u32,
    pub hold_s: u32,
    /// How often a download is tried, and the seconds between two tries.
    pub tries: u32,
    pub pause_s: u32,
}

impl Install {
    /// The archive's name `named` with the processors in it.
    pub(crate) fn name(&self, named: &str) -> String {
        named.replace(ARCH, &self.arch)
    }

    /// The script's own file name, on the website and in the folder it keeps a copy in.
    pub(crate) fn file(&self) -> PathBuf {
        PathBuf::from(Path::new(&self.script).file_name().unwrap_or_default())
    }

    /// What a person copies, once the script for the program `app` lies at `address`; it says `failed` when nothing came.
    pub(crate) fn command(&self, address: &str, app: &str, failed: &str) -> String {
        self.command
            .replace(SCRIPT, address)
            .replace(STALL, &self.stall_s.to_string())
            .replace(APP, app)
            .replace(FAILED, failed)
    }

    /// Rejects a path off its root, a word of more than plain letters, a name without the version, a command that lacks
    /// a part, and no wait or try.
    pub(super) fn check(&self) -> Result<(), ConfigError> {
        let rel = [
            ("install.script", &self.script),
            ("install.texts", &self.texts),
            ("install.home", &self.home),
            ("install.commands", &self.commands),
        ];
        first_failing(&rel, is_relative_plain, ConfigError::NotRelative)?;
        if !self.parts.iter().all(|p| is_relative_plain(p)) {
            return Err(ConfigError::NotRelative("install.parts"));
        }
        let words = [
            ("install.arch", &self.arch),
            ("install.home", &self.home),
            ("install.commands", &self.commands),
        ];
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
        let word = |v: &str| v.chars().all(plain);
        first_failing(&words, word, ConfigError::NotPlain)?;
        if !is_plain_name(&self.folder) {
            return Err(ConfigError::NotPlain("install.folder"));
        }
        if !self.folder.contains(VERSION) {
            return Err(ConfigError::Lacks("install.folder", VERSION));
        }
        let marks = [SCRIPT, STALL, APP, FAILED];
        if let Some(mark) = marks.iter().find(|m| !self.command.contains(**m)) {
            return Err(ConfigError::Lacks("install.command", mark));
        }
        if self.press.trim().is_empty() {
            return Err(ConfigError::EmptyValue("install.press"));
        }
        let numbers = [
            ("install.wait_s", self.wait_s),
            ("install.stall_s", self.stall_s),
            ("install.hold_s", self.hold_s),
            ("install.tries", self.tries),
            ("install.pause_s", self.pause_s),
        ];
        let none = numbers.iter().find(|(_, number)| *number == 0);
        none.map_or(Ok(()), |(name, _)| Err(ConfigError::ZeroValue(name)))
    }
}
