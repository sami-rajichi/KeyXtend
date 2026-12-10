//! The `Store`: every module's settings, read with repair, changed with checks, saved as changes only.

use crate::file::{self, Loaded, Outcome, SaveError};
use crate::names::{FILE_HEADER, Files, VERSION_KEY};
use crate::section::{self, Section};
use kx_module_api::{ModuleId, Notice, SettingsError, SettingsSpec, keys};
use serde::ser::{Serialize, SerializeMap, Serializer};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::panic::{self, AssertUnwindSafe};
use thiserror::Error;
use toml::{Table, Value};

/// What `Store::load` found: notices for the user and modules whose spec is broken.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadReport {
    /// The file's notices, then one per section problem, in registration order.
    pub notices: Vec<Notice>,
    /// Modules whose spec is broken, registered twice, or whose settings code panicked.
    /// They get no settings, and their file section stays as it was.
    pub broken: Vec<ModuleId>,
}

/// Why a change or a save was refused.
#[derive(Debug, Error)]
pub enum StoreError {
    /// No registered module with a sound spec has this id.
    #[error("module {0} has no settings in the store")]
    Unknown(ModuleId),
    /// The module's section comes from a newer version and is kept as it is.
    #[error("the settings of {0} come from a newer version and cannot change")]
    Newer(ModuleId),
    /// The module's settings code panicked; nothing changed.
    #[error("the settings code of module {0} panicked")]
    Panicked(ModuleId),
    /// The version key belongs to the store, not to the module.
    #[error("{} is the section version, not a setting", VERSION_KEY)]
    Reserved,
    /// Another program held the settings file at load, so this run never writes it.
    #[error("the settings file was locked at start, so it is not saved this run")]
    Locked,
    /// The module's validator refused the change.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// The settings could not be written as TOML text.
    #[error("the settings cannot be written as TOML")]
    Text(#[from] toml::ser::Error),
    /// The settings file could not be saved.
    #[error(transparent)]
    File(#[from] SaveError),
}

/// A failed save, with a notice the first time saving fails since the last success.
#[derive(Debug, Error)]
#[error("the settings were not saved")]
pub struct Unsaved {
    /// Why the save failed.
    #[source]
    pub error: StoreError,
    /// The `settings-unsaved` notice, or `None` when the user was already told.
    pub notice: Option<Notice>,
}

/// Every registered module's settings, plus the file entries no module owns.
#[derive(Debug)]
pub struct Store {
    /// Where the settings file lives; `None` for a fresh store, which reads and writes no file.
    files: Option<Files>,
    /// The registered modules with a sound spec.
    sections: BTreeMap<ModuleId, Section>,
    /// Unknown sections, top-level keys and broken modules' sections, written back as they were.
    kept: Table,
    /// True when the file does not match the store.
    unsaved: bool,
    /// True when the user was told that saving failed, until a save succeeds.
    warned: bool,
    /// True when the file was locked at load, so this run must never write it.
    locked: bool,
}

/// One top-level entry of the written file.
enum Entry<'a> {
    /// A kept entry, written as it was read.
    Kept(&'a Value),
    /// A module's version and changes.
    Changes(u32, &'a Table),
}

impl Serialize for Entry<'_> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Kept(value) => value.serialize(out),
            Self::Changes(version, changes) => {
                let mut map = out.serialize_map(None)?;
                map.serialize_entry(VERSION_KEY, version)?;
                for (key, value) in *changes {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
        }
    }
}

impl Store {
    /// Reads the settings file and each registered module's section, in registration order.
    #[must_use]
    pub fn load(files: Files, specs: &[(ModuleId, &'static SettingsSpec)]) -> (Self, LoadReport) {
        let loaded = file::load(&files);
        Self::read(Some(files), loaded, specs)
    }

    /// Each registered module's defaults, read from no file; its saves write nothing, for a run that keeps nothing
    /// (ADR-0037).
    #[must_use]
    pub fn fresh(specs: &[(ModuleId, &'static SettingsSpec)]) -> (Self, LoadReport) {
        let empty = Loaded {
            table: Table::new(),
            outcome: Outcome::Fresh,
            notices: Vec::new(),
        };
        Self::read(None, empty, specs)
    }

    /// The store over `loaded`, the file's table, reading each section in registration order.
    fn read(
        files: Option<Files>,
        loaded: Loaded,
        specs: &[(ModuleId, &'static SettingsSpec)],
    ) -> (Self, LoadReport) {
        let mut store = Self {
            files,
            sections: BTreeMap::new(),
            kept: Table::new(),
            unsaved: matches!(loaded.outcome, Outcome::Restored | Outcome::Defaults),
            warned: false,
            locked: loaded.outcome == Outcome::Locked,
        };
        let mut report = LoadReport {
            notices: loaded.notices,
            broken: Vec::new(),
        };
        let mut table = loaded.table;
        let mut seen = BTreeSet::new();
        for &(id, spec) in specs {
            let raw = table.get(id.as_str()).cloned();
            let read = seen
                .insert(id)
                .then(|| section::guarded_read(id, spec, raw))
                .flatten();
            let Some(read) = read else {
                report.broken.push(id);
                continue;
            };
            table.remove(id.as_str());
            store.unsaved |= read.repaired;
            report.notices.extend(read.notice);
            store.sections.insert(id, read.section);
        }
        store.kept = table;
        (store, report)
    }

    /// The module's settings without the version key, ready for `parse_as`.
    #[must_use]
    pub fn get(&self, module: ModuleId) -> Option<&Table> {
        self.sections.get(&module).map(|s| &s.effective)
    }

    /// Sets one value when the module's validator accepts the result; true when the stored value changed.
    ///
    /// # Errors
    /// As `set_all`; nothing changes then.
    pub fn set(&mut self, module: ModuleId, key: &str, value: Value) -> Result<bool, StoreError> {
        self.set_all(module, Table::from_iter([(key.to_owned(), value)]))
    }

    /// Sets every value of `values` when the validator accepts them together; true when the stored values changed.
    ///
    /// # Errors
    /// `Unknown`, `Newer`, `Reserved`, `Panicked`, or the validator's `Settings` error; nothing changes then.
    pub fn set_all(&mut self, module: ModuleId, values: Table) -> Result<bool, StoreError> {
        let section = self.sections.get_mut(&module);
        let section = open(module, section, &values)?;
        // Nothing changes before the validator returns, so a panic leaves the section as it was.
        let changed = guarded(module, || section.set_all(values))?;
        self.unsaved |= changed;
        Ok(changed)
    }

    /// Checks `values` as `set_all` would, and changes nothing.
    ///
    /// # Errors
    /// As `set_all`.
    pub fn check_all(&self, module: ModuleId, values: &Table) -> Result<(), StoreError> {
        let section = open(module, self.sections.get(&module), values)?;
        guarded(module, || section.next(values)).map(drop)
    }

    /// The module's defaults, which Reset writes back; `None` when the store does not hold it.
    #[must_use]
    pub fn defaults(&self, module: ModuleId) -> Option<&Table> {
        self.sections.get(&module).map(Section::defaults)
    }

    /// True when the module's section comes from a newer version, so it cannot change.
    #[must_use]
    pub fn is_newer(&self, module: ModuleId) -> bool {
        self.sections
            .get(&module)
            .is_some_and(|s| s.newer.is_some())
    }

    /// True when the file does not match the store yet, after a repair at load or a change.
    /// Never true while the file was locked at load, since this run must not write it, nor for a fresh store.
    #[must_use]
    pub fn needs_save(&self) -> bool {
        self.unsaved && !self.locked && self.files.is_some()
    }

    /// The file text: the header line, each module's changes after its version, and every kept entry as it was.
    ///
    /// # Errors
    /// `Text` when TOML cannot represent a value.
    pub fn to_text(&self) -> Result<String, StoreError> {
        let mut doc: BTreeMap<&str, Entry<'_>> = self
            .kept
            .iter()
            .map(|(key, value)| (key.as_str(), Entry::Kept(value)))
            .collect();
        for (id, section) in &self.sections {
            let entry = match &section.newer {
                Some(raw) => Entry::Kept(raw),
                None if section.changes.is_empty() => continue,
                None => Entry::Changes(section.version(), &section.changes),
            };
            doc.insert(id.as_str(), entry);
        }
        Ok(format!("{FILE_HEADER}{}", toml::to_string(&doc)?))
    }

    /// Writes `to_text` to the settings file safely; a fresh store writes nothing and succeeds.
    ///
    /// # Errors
    /// `Unsaved` with the cause, and a notice the first time since the last success.
    /// A file locked at load refuses with `Locked` and no notice, as the load already told the user.
    pub fn save(&mut self) -> Result<(), Unsaved> {
        if self.locked {
            let error = StoreError::Locked;
            return Err(Unsaved {
                error,
                notice: None,
            });
        }
        let Some(files) = &self.files else {
            return Ok(());
        };
        let saved = self
            .to_text()
            .and_then(|text| Ok(file::save(files, &text)?));
        match saved {
            Ok(()) => {
                self.unsaved = false;
                self.warned = false;
                Ok(())
            }
            Err(error) => {
                let notice = (!self.warned).then(|| Notice::plain(keys::SETTINGS_UNSAVED));
                self.warned = true;
                Err(Unsaved { error, notice })
            }
        }
    }
}

/// `module`'s section when `values` may change it: held, not from a newer version, and without the version key.
fn open<S: Deref<Target = Section>>(
    module: ModuleId,
    section: Option<S>,
    values: &Table,
) -> Result<S, StoreError> {
    let section = section.ok_or(StoreError::Unknown(module))?;
    if section.newer.is_some() {
        return Err(StoreError::Newer(module));
    }
    if values.contains_key(VERSION_KEY) {
        return Err(StoreError::Reserved);
    }
    Ok(section)
}

/// Runs `check`, which calls `module`'s settings code; a panic in it is `Panicked`.
fn guarded<T>(
    module: ModuleId,
    check: impl FnOnce() -> Result<T, SettingsError>,
) -> Result<T, StoreError> {
    let run = panic::catch_unwind(AssertUnwindSafe(check));
    Ok(run.map_err(|_| StoreError::Panicked(module))??)
}
