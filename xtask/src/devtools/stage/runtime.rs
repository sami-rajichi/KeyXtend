//! Microsoft's Visual C++ runtime beside a Windows program: copied from the folder Visual Studio keeps for shipping it,
//! which Visual Studio's own finder names, and never taken for a part of Windows.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::config::each;
use super::{Copy, StageError, check};
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::uiaccess::pe::{COFF_LEN, PE_AT, PE_MAGIC, u32_at};
use crate::devtools::{DevError, paths, ps};

/// Where the linker's major and minor version bytes lie in the optional header.
const LINKER_AT: usize = 2;
/// How much of a file holds its header.
const HEAD: u64 = 4096;

/// Where the runtime is found and which of its libraries ship, from a system table's `runtime`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Runtime {
    /// The libraries that ship; the import walk proves each one is needed.
    pub libs: Vec<String>,
    /// How the runtime's library names start, shipped or not, so the PC's own copy never stands in for a missing one.
    pub family: Vec<String>,
    /// The env var naming the folder that holds `finder`.
    pub finder_env: String,
    /// Visual Studio's finder, at the place Microsoft documents.
    pub finder: String,
    /// What the finder is asked; it answers with Visual Studio's folder.
    pub ask: Vec<String>,
    /// The file, in Visual Studio's folder, that holds the runtime's version.
    pub version: String,
    /// The folder, in Visual Studio's, that holds each version's libraries.
    pub folder: String,
    /// The processor's folder in a version.
    pub arch: String,
    /// How the name of the libraries' folder there starts and ends, around the toolset's number.
    pub set: [String; 2],
}

/// A toolset's version: its major and minor number.
pub(crate) type Toolset = (u8, u8);

/// A staged file built with a newer toolset than the staged runtime, which Microsoft does not support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Behind {
    /// The file, relative to the stage.
    pub by: String,
    /// The toolset that built it.
    pub built: Toolset,
    /// The runtime's.
    pub runtime: Toolset,
}

impl std::fmt::Display for Behind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ((major, minor), (old_major, old_minor)) = (self.built, self.runtime);
        write!(
            f,
            "{} was built with C++ {major}.{minor}, but the runtime is {old_major}.{old_minor}",
            self.by
        )
    }
}

impl Runtime {
    /// Rejects empty lists, libraries that are not plain names of the family, and places that are not relative.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let filled = |v: &str| !v.trim().is_empty();
        each(
            "runtime",
            &self.libs,
            paths::is_plain_name,
            ConfigError::NotPlain,
        )?;
        each("family", &self.family, filled, ConfigError::EmptyValue)?;
        each("ask", &self.ask, filled, ConfigError::EmptyValue)?;
        if !self.libs.iter().all(|l| self.owns(l)) {
            return Err(ConfigError::NotListed("runtime", "family"));
        }
        let named = [("finder_env", &self.finder_env)];
        first_failing(&named, filled, ConfigError::EmptyValue)?;
        let places = [&self.finder, &self.version, &self.folder, &self.arch];
        let places = places.map(|p| ("runtime", p));
        first_failing(&places, paths::is_relative_plain, ConfigError::NotRelative)
    }

    /// True if `lib` is named like one of the runtime's libraries.
    pub(crate) fn owns(&self, lib: &str) -> bool {
        let lib = check::key(lib);
        self.family.iter().any(|f| lib.starts_with(&check::key(f)))
    }

    /// The staged paths of the libraries, in the programs' folder `bin`.
    pub(crate) fn plan(&self, from: &Path, bin: &Path) -> Vec<Copy> {
        let lib = |name: &String| Copy {
            from: from.join(name),
            to: bin.join(name),
        };
        self.libs.iter().map(lib).collect()
    }

    /// The folder of the libraries, asked of Visual Studio's finder.
    pub(crate) fn find(&self, env: impl Fn(&str) -> Option<String>) -> Result<PathBuf, DevError> {
        self.place(&self.studio(env)?)
    }

    /// Each library that ships, with the runtime's version.
    pub(crate) fn versions(
        &self,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Vec<(String, String)>, DevError> {
        let version = self.version_in(&self.studio(env)?)?;
        let libs = self.libs.iter();
        Ok(libs.map(|lib| (lib.clone(), version.clone())).collect())
    }

    /// Visual Studio's folder, as its finder names it.
    fn studio(&self, env: impl Fn(&str) -> Option<String>) -> Result<PathBuf, DevError> {
        let key = &self.finder_env;
        let base = env(key).map(PathBuf::from).filter(|p| p.is_absolute());
        let base = base.ok_or_else(|| DevError::MissingEnv(key.clone()))?;
        let finder = paths::text(&paths::join_rel(base, &self.finder));
        let answer = ps::run(&self.finder, &finder, &self.ask)?;
        Ok(PathBuf::from(answer.trim()))
    }

    /// The version of the runtime in the Visual Studio at `studio`.
    fn version_in(&self, studio: &Path) -> Result<String, DevError> {
        let file = paths::join_rel(studio.to_path_buf(), &self.version);
        let version = std::fs::read_to_string(file).unwrap_or_default();
        let version = version.trim();
        if paths::is_plain_name(version) {
            Ok(version.to_owned())
        } else {
            Err(StageError::NoRuntime(paths::text(studio)).into())
        }
    }

    /// The folder of the libraries in the Visual Studio at `studio`.
    fn place(&self, studio: &Path) -> Result<PathBuf, DevError> {
        let none = || DevError::from(StageError::NoRuntime(paths::text(studio)));
        let sets = paths::join_rel(studio.to_path_buf(), &self.folder);
        let sets = sets.join(self.version_in(studio)?).join(&self.arch);
        let [start, end] = &self.set;
        let ours = |p: &PathBuf| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with(start) && name.ends_with(end)
        };
        let mut found = std::fs::read_dir(sets).map_err(|_| none())?;
        let found = found.find_map(|e| e.ok().map(|e| e.path()).filter(ours));
        found.ok_or_else(none)
    }

    /// The stage-relative one of `files` in `stage` of the newest toolset, if that is newer than the staged runtime's.
    pub(crate) fn behind(&self, stage: &Path, files: &[PathBuf]) -> Option<Behind> {
        let ours = |f: &Path| {
            f.file_name()
                .is_some_and(|n| self.owns(&n.to_string_lossy()))
        };
        let built = files
            .iter()
            .filter_map(|f| Some((toolset(&stage.join(f))?, f)));
        let (own, others): (Vec<_>, Vec<_>) = built.partition(|(_, f)| ours(f));
        let (runtime, _) = own.into_iter().min()?;
        let (built, by) = others.into_iter().max()?;
        let by = paths::text(by);
        (built > runtime).then_some(Behind { by, built, runtime })
    }
}

/// The toolset whose linker made the program or library at `path`, from its header; none for any other file.
fn toolset(path: &Path) -> Option<Toolset> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(HEAD).read_to_end(&mut bytes).ok()?;
    let pe = usize::try_from(u32_at(&bytes, PE_AT)?).ok()?;
    let magic = bytes.get(pe..pe.checked_add(PE_MAGIC.len())?)?;
    let at = pe + PE_MAGIC.len() + COFF_LEN + LINKER_AT;
    let version = (*bytes.get(at)?, *bytes.get(at + 1)?);
    (magic == PE_MAGIC).then_some(version)
}

#[cfg(test)]
mod tests;
