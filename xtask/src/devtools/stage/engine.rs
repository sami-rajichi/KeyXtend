//! The speech engine in the stage (ADR-0044, ADR-0101): its parts go from the worker's release build to beside the
//! worker, the processor part every machine runs must be there, and only a graphics-card part may import the driver.

use std::path::Path;

use serde::Deserialize;

use super::config::each;
use super::os::Format;
use super::{Copy, StageError, check};
use crate::config::ConfigError;
use crate::devtools::{DevError, paths};

/// One system's engine parts, build features and graphics driver, from its table's `engine`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Engine {
    /// The worker's features in the stage build, beyond its defaults; never the gate's.
    #[serde(default)]
    pub features: Vec<String>,
    /// Parts the worker imports, which the import walk reaches.
    pub linked: Vec<String>,
    /// Parts the engine loads from the worker's folder at run time; the walk starts at each.
    pub loaded: Vec<String>,
    /// The loaded part every processor runs, which the stage must hold.
    pub floor: String,
    /// The graphics driver's library, never staged, and the only parts that may import it; none without a card part.
    #[serde(default)]
    pub driver: Option<Driver>,
}

/// A library the system's graphics driver brings, and its allowed importers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Driver {
    /// The library's file name.
    pub lib: String,
    /// The staged parts, beside the worker, that may import it.
    pub by: Vec<String>,
}

impl Engine {
    /// Rejects empty lists, parts that are not plain `format` library names, a floor off `loaded`, a driver importer
    /// that is not a part, and a blank feature.
    pub(crate) fn validate(&self, format: Format) -> Result<(), ConfigError> {
        let not_lib = |name: &'static str| ConfigError::NotType(name, format.ext());
        for (name, list) in [("linked", &self.linked), ("loaded", &self.loaded)] {
            each(name, list, paths::is_plain_name, ConfigError::NotPlain)?;
            each(name, list, |v| format.is_lib(Path::new(v)), not_lib)?;
        }
        if !self.loaded.contains(&self.floor) {
            return Err(ConfigError::NotListed("floor", "loaded"));
        }
        if self.features.iter().any(|f| f.trim().is_empty()) {
            return Err(ConfigError::BlankEntry("features"));
        }
        self.driver
            .as_ref()
            .map_or(Ok(()), |d| self.check_driver(d, format))
    }

    /// The driver must be a plain name, imported only by listed parts of `format`.
    fn check_driver(&self, driver: &Driver, format: Format) -> Result<(), ConfigError> {
        let not_lib = |name: &'static str| ConfigError::NotType(name, format.ext());
        each(
            "driver",
            &driver.by,
            paths::is_plain_name,
            ConfigError::NotPlain,
        )?;
        each(
            "driver",
            &driver.by,
            |v| format.is_lib(Path::new(v)),
            not_lib,
        )?;
        if !paths::is_plain_name(&driver.lib) {
            return Err(ConfigError::NotPlain("driver"));
        }
        if driver.by.iter().any(|b| !self.parts().any(|p| p == b)) {
            return Err(ConfigError::NotListed("driver", "engine"));
        }
        Ok(())
    }

    /// Every part, linked then loaded.
    pub(crate) fn parts(&self) -> impl Iterator<Item = &String> {
        self.linked.iter().chain(&self.loaded)
    }
}

/// The copies of every part from the `release` folder to beside the worker, in the programs' folder `bin`.
pub(crate) fn plan(engine: &Engine, release: &Path, bin: &Path) -> Vec<Copy> {
    let part = |name: &String| Copy {
        from: release.join(name),
        to: bin.join(name),
    };
    engine.parts().map(part).collect()
}

/// Refuses the programs' folder `bin` of a stage when the floor part is not in it.
pub(crate) fn check(bin: &Path, engine: &Engine) -> Result<(), DevError> {
    if bin.join(&engine.floor).is_file() {
        Ok(())
    } else {
        Err(StageError::NoFloor(engine.floor.clone()).into())
    }
}

/// Fails if `file` imports the driver but is not a part in the programs' folder `bin` that `driver` allows.
pub(crate) fn guard(
    file: &Path,
    imports: &[String],
    driver: &Driver,
    bin: &Path,
) -> Result<(), DevError> {
    let name = check::key(&file.file_name().unwrap_or_default().to_string_lossy());
    let beside = file.parent() == Some(bin);
    let allowed = beside && driver.by.iter().any(|b| check::key(b) == name);
    match imports
        .iter()
        .find(|lib| check::key(lib) == check::key(&driver.lib))
    {
        Some(lib) if !allowed => {
            let (by, lib) = (paths::text(file), lib.clone());
            Err(StageError::DriverImport { by, lib }.into())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
