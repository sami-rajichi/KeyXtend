//! The setup helper in the stage (ADR-0115): on Windows it is built in release and staged beside the app. The installer
//! runs it as an administrator, so its manifest asks for that and never for uiAccess, and it imports at start only
//! libraries Windows takes from System32 alone.

use std::path::Path;

use serde::Deserialize;

use super::check::refuse_gate;
use super::config::{each, exe};
use super::os::{Format, OsStage};
use super::walk::is_api_set;
use super::{StageConfig, StageError, pe, worker};
use crate::config::ConfigError;
use crate::devtools::check::manifest_value;
use crate::devtools::config::first_failing;
use crate::devtools::uiaccess::{ADMIN, ELEMENT, LEVEL, switch};
use crate::devtools::{DevError, paths};

/// The helper's package and its libraries, from Windows' table's `setup`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Setup {
    /// The package, whose program has the same name.
    pub package: String,
    /// Libraries Windows takes from System32 alone, which the helper may import at start.
    pub known: Vec<String>,
    /// Libraries the helper's build delay-loads, until it has pinned System32.
    pub delayed: Vec<String>,
}

impl Setup {
    /// Rejects a package that is no plain name, an empty list, a name that is no `format` library, and a library on
    /// both lists.
    pub(crate) fn validate(&self, format: Format) -> Result<(), ConfigError> {
        let package = [("setup", &self.package)];
        first_failing(&package, paths::is_plain_name, ConfigError::NotPlain)?;
        let not_lib = |name: &'static str| ConfigError::NotType(name, format.ext());
        for (name, list) in [("known", &self.known), ("delayed", &self.delayed)] {
            each(name, list, paths::is_plain_name, ConfigError::NotPlain)?;
            each(name, list, |v| format.is_lib(Path::new(v)), not_lib)?;
        }
        let both = |d: &String| self.known.iter().any(|k| format.same(k, d));
        if self.delayed.iter().any(both) {
            return Err(ConfigError::Same("known", "delayed"));
        }
        Ok(())
    }

    /// The helper's program file name.
    pub(crate) fn program(&self) -> String {
        exe(&self.package)
    }

    /// True when Windows takes `lib` from System32 alone: one of `known`, or an API set of `os`.
    fn system(&self, os: &OsStage, lib: &str) -> bool {
        let known = self.known.iter().any(|k| os.format.same(k, lib));
        known || is_api_set(lib, &os.api_sets)
    }
}

/// Refuses the programs' folder `bin` when `os` ships the helper and it is missing or holds a gate flag, when its
/// manifest asks for no administrator or for uiAccess, or when it imports at start a library off `known`.
pub(crate) fn check(bin: &Path, config: &StageConfig, os: &OsStage) -> Result<(), DevError> {
    let Some(setup) = &os.setup else {
        return Ok(());
    };
    let name = setup.program();
    let path = bin.join(&name);
    if !path.is_file() {
        return Err(StageError::NoSetup(name).into());
    }
    let bytes = std::fs::read(&path)?;
    refuse_gate(&bytes, &config.gate_flags(), Path::new(&name))?;
    if !admin_only(switch::manifest_of(&bytes).unwrap_or_default()) {
        return Err(StageError::SetupLevel(name).into());
    }
    let direct = pe::direct(&bytes).ok_or_else(|| StageError::BadPe(name.clone()))?;
    match direct.into_iter().find(|lib| !setup.system(os, lib)) {
        Some(lib) => Err(StageError::SetupImport { exe: name, lib }.into()),
        None => Ok(()),
    }
}

/// True when the manifest text `manifest` asks for an administrator and none of its elements asks for uiAccess. The
/// helper's code holds the switch's texts, so only its manifest tells.
fn admin_only(manifest: &[u8]) -> bool {
    let text = String::from_utf8_lossy(manifest);
    let level = manifest_value(&text, ELEMENT, LEVEL);
    level.is_some_and(|l| l == ADMIN) && !worker::asks_anywhere(manifest)
}

#[cfg(test)]
mod tests;
