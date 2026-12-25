//! The kernel's own settings section: the switched-off modules, the start at sign-in, the log limits and the hidden
//! copies kept.

use super::{KERNEL, Kernel};
use crate::log;
use kx_module_api::{ModuleId, Settings, SettingsError, SettingsSpec, parse_as, validate_as};
use serde::{Deserialize, Serialize};
use toml::Table;

/// The smallest log file cap, in MiB.
pub(crate) const MIN_LOG_MB: u32 = 1;
/// The largest log file cap, in MiB, so a hand-edited value cannot fill the disk.
pub(crate) const MAX_LOG_MB: u32 = 100;

/// The key of the switched-off list in the kernel's section.
pub(super) const DISABLED_KEY: &str = "disabled";
/// The key of the hidden copies the user kept, which the app adds to through `Kernel::set_setting`.
pub const KEPT_KEY: &str = "kept_copies";

/// How the store reads the kernel's section: version 1, with the defaults embedded.
pub static SPEC: SettingsSpec = SettingsSpec {
    version: 1,
    defaults: include_str!("../../defaults.toml"),
    migrations: &[],
    validate: validate_as::<KernelSettings>,
    page: include_str!("../../settings-page.toml"),
    live: false,
    offers: None,
};

/// The kernel's settings: switched-off modules, the start at sign-in, the log limits and the hidden copies kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KernelSettings {
    /// Ids of the modules the user switched off.
    pub disabled: Vec<String>,
    /// The app stays when the system's sign-in entry starts it; else that start ends at once (ADR-0110).
    pub sign_in: bool,
    /// The least important level written, one of `log::LOG_LEVELS`.
    pub log_level: String,
    /// The largest log file, in MiB.
    pub log_max_mb: u32,
    /// Package folders whose hidden copy of our data the user kept (ADR-0037); names only, never paths.
    pub kept_copies: Vec<String>,
}

impl KernelSettings {
    /// The settings in the embedded `defaults.toml`, for a log opened before any settings load.
    ///
    /// # Errors
    /// `SettingsError::Parse` when the defaults do not parse, or the error from `check`.
    pub fn from_defaults() -> Result<Self, SettingsError> {
        SPEC.defaults_as()
    }
}

impl Settings for KernelSettings {
    fn check(&self) -> Result<(), SettingsError> {
        let invalid = |why: &str| Err(SettingsError::Invalid(why.to_owned()));
        if log::level(&self.log_level).is_none() {
            return invalid("log_level is not a level name");
        }
        if !(MIN_LOG_MB..=MAX_LOG_MB).contains(&self.log_max_mb) {
            return invalid("log_max_mb is outside its range");
        }
        if self.disabled.iter().any(String::is_empty) {
            return invalid("disabled holds an empty id");
        }
        if self.kept_copies.iter().any(String::is_empty) {
            return invalid("kept_copies holds an empty name");
        }
        Ok(())
    }
}

impl Kernel {
    /// The kernel's own settings, already repaired, so the app can open its log before any module
    /// starts; `None` before `load`.
    #[must_use]
    pub fn kernel_settings(&self) -> Option<KernelSettings> {
        let table = self.store.get(KERNEL)?;
        parse_as(&table).ok()
    }

    /// The ids the user switched off, never an essential module's, even in a hand-edited file; none before load.
    pub(super) fn disabled(&self) -> Vec<String> {
        let mut list = (self.kernel_settings()).map_or_default(|s| s.disabled);
        let essential = |d: &String| {
            (self.slots.iter()).any(|s| s.manifest.essential && s.manifest.id.as_str() == d)
        };
        list.retain(|d| !essential(d));
        list
    }

    pub(super) fn is_disabled(&self, id: ModuleId) -> bool {
        switched_off(&self.disabled(), id)
    }
}

/// True when module `id` is in `list`, the ids the user switched off.
pub(super) fn switched_off(list: &[String], id: ModuleId) -> bool {
    list.iter().any(|d| d == id.as_str())
}

/// True when a write of `values` to `owner` touches the disabled list, which only `set_enabled` changes.
pub(crate) fn switch_key(owner: ModuleId, values: &Table) -> bool {
    owner == KERNEL && values.contains_key(DISABLED_KEY)
}

#[cfg(test)]
mod tests;
