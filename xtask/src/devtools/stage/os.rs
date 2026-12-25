//! One system's stage table, `[workspace.metadata.stage.<system>]`: how its programs are read, where Qt's files come
//! from and go, the network rule, the libraries every target system has, and whether the worker, the packs and the
//! setup helper ship.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::config::each;
use super::desktop::Desktop;
use super::engine::Engine;
use super::qt::QtDirs;
use super::runtime::Runtime;
use super::setup::Setup;
use super::system::{self, Base, System};
use super::walk::Links;
use super::xcb::Xcb;
use super::{Copy, check, elf, pe};
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::{DevError, paths};

/// The system whose table a stage runs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Host {
    /// Windows' table.
    Windows,
    /// Linux's table.
    Linux,
}

impl Host {
    /// Every system with a stage table.
    pub(crate) const ALL: [Self; 2] = [Self::Windows, Self::Linux];

    /// The system's name, as its stage table and the table of notices name it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
        }
    }

    /// The system xtask is built for, if it has a stage table.
    pub(crate) fn here() -> Option<Self> {
        if cfg!(windows) {
            Some(Self::Windows)
        } else if cfg!(target_os = "linux") {
            Some(Self::Linux)
        } else {
            None
        }
    }
}

/// How the check reads a staged program or library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Format {
    /// Windows' PE images: their imports load from the program's folder.
    Pe,
    /// ELF files: their needed libraries load from their own RUNPATH.
    Elf,
}

impl Format {
    /// The extension of this format's libraries.
    pub(crate) fn ext(self) -> &'static str {
        match self {
            Self::Pe => pe::LIB_EXT,
            Self::Elf => elf::LIB_EXT,
        }
    }

    /// True if `path` names a library of this format.
    pub(crate) fn is_lib(self, path: &Path) -> bool {
        match self {
            Self::Pe => pe::is_lib(path),
            Self::Elf => elf::is_lib(path),
        }
    }

    /// The key this format's loader matches a name by: its lower-case text for PE, the text itself for ELF.
    pub(crate) fn key(self, name: &str) -> String {
        match self {
            Self::Pe => check::key(name),
            Self::Elf => name.to_owned(),
        }
    }

    /// The key of the stage-relative `path`: each part by `key`.
    pub(crate) fn path_key(self, path: &Path) -> String {
        check::joined(path, |part| self.key(part))
    }

    /// True if this format's loader takes `a` and `b` for one name.
    pub(crate) fn same(self, a: &str, b: &str) -> bool {
        self.key(a) == self.key(b)
    }

    /// What the file at `path` asks its loader for.
    pub(crate) fn read(self, path: &Path) -> Result<Links, DevError> {
        match self {
            Self::Pe => pe::read(path).map(Links::from),
            Self::Elf => elf::read(path),
        }
    }
}

/// What of the worker ships beside a system's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum WorkerPart {
    /// Nothing, as no module there asks it anything.
    None,
    /// The worker built without its default features, so without the speech engine.
    Plain,
    /// The worker with its stage features, the speech engine and the voice files.
    Engine,
}

impl WorkerPart {
    /// True when the worker program ships.
    pub(crate) fn ships(self) -> bool {
        self != Self::None
    }

    /// True when the speech engine and the voice files ship with it.
    pub(crate) fn speaks(self) -> bool {
        self == Self::Engine
    }
}

/// Qt's own layout, mirrored in the stage: folders under the stage, as Qt's are under its prefix.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layout {
    /// The programs' folder.
    pub bin: String,
    /// Qt's libraries' folder.
    pub lib: String,
    /// The folder holding Qt's plugin folders.
    pub plugins: String,
}

/// Qt's network library and its allowed importers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Network {
    /// The library's file name.
    pub lib: String,
    /// The file names of the staged libraries and plugins that may import it.
    pub by: Vec<String>,
}

/// One system's files and loader rules.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OsStage {
    /// How the check reads each staged program and library.
    pub format: Format,
    /// The qmake key of the folder Qt's libraries come from.
    pub libs_from: String,
    /// Qt's own layout, mirrored; without one, every file sits beside the program.
    #[serde(default)]
    pub layout: Option<Layout>,
    /// Qt libraries, staged in the layout's library folder.
    pub libs: Vec<String>,
    /// Qt plugins, from Qt's plugins folder, staged in the same subfolders.
    pub plugins: Vec<String>,
    /// Qt QML module files, from Qt's qml folder, staged in `qml_dir`.
    pub qml: Vec<String>,
    /// Qt's network library and the only staged files allowed to import it.
    pub network: Network,
    /// Name prefixes of Windows API sets, which never load from a folder.
    #[serde(default)]
    pub api_sets: Vec<String>,
    /// Windows' system folder, under the Windows folder.
    #[serde(default)]
    pub system_dir: Option<String>,
    /// Libraries every target system has, by name, each with its packages.
    #[serde(default)]
    pub system: System,
    /// The oldest Linux an ELF stage starts on, which bounds the versions its files ask for.
    #[serde(default)]
    pub base: Option<Base>,
    /// X11's helper libraries, which ship beside Qt's.
    #[serde(default)]
    pub xcb: Option<Xcb>,
    /// The compiler's runtime, which ships beside the program where the system has none of its own.
    #[serde(default)]
    pub runtime: Option<Runtime>,
    /// What of the worker ships beside the program.
    pub worker: WorkerPart,
    /// The speech engine's parts and build, which ship when `worker` speaks (ADR-0101).
    #[serde(default)]
    pub engine: Option<Engine>,
    /// The word packs ship beside the program.
    pub words: bool,
    /// What the system's desktop shows the app by, where it reads files for that.
    #[serde(default)]
    pub desktop: Option<Desktop>,
    /// The installer's helper, where it ships beside the app (ADR-0115).
    #[serde(default)]
    pub setup: Option<Setup>,
}

impl OsStage {
    /// Rejects empty or unplain lists, a library of another format, network names off the lists, a format's missing
    /// system rule, a layout or desktop folder off the stage, and a speaking worker without a valid engine.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let named = [("libs_from", &self.libs_from)];
        first_failing(&named, |v| !v.trim().is_empty(), ConfigError::EmptyValue)?;
        self.check_lists()?;
        self.check_network()?;
        self.check_system()?;
        self.check_layout()?;
        self.check_engine()?;
        self.runtime.as_ref().map_or(Ok(()), Runtime::validate)?;
        self.xcb
            .as_ref()
            .map_or(Ok(()), |x| x.validate(self.format))?;
        self.setup
            .as_ref()
            .map_or(Ok(()), |s| s.validate(self.format))?;
        self.desktop.as_ref().map_or(Ok(()), Desktop::validate)
    }

    /// Every list must hold plain names or relative paths, and libraries and plugins must be of the table's format.
    fn check_lists(&self) -> Result<(), ConfigError> {
        each(
            "libs",
            &self.libs,
            paths::is_plain_name,
            ConfigError::NotPlain,
        )?;
        for (name, list) in [("plugins", &self.plugins), ("qml", &self.qml)] {
            each(
                name,
                list,
                paths::is_relative_plain,
                ConfigError::NotRelative,
            )?;
        }
        let not_lib = |name: &'static str| ConfigError::NotType(name, self.format.ext());
        for (name, list) in [("libs", &self.libs), ("plugins", &self.plugins)] {
            each(name, list, |v| self.format.is_lib(Path::new(v)), not_lib)?;
        }
        Ok(())
    }

    /// The network library must be in `libs`, and each importer the file name of a listed library or plugin, so a
    /// rename there cannot leave the guard idle.
    fn check_network(&self) -> Result<(), ConfigError> {
        let lib = [("network", &self.network.lib)];
        first_failing(&lib, paths::is_plain_name, ConfigError::NotPlain)?;
        let by = &self.network.by;
        each("network", by, paths::is_plain_name, ConfigError::NotPlain)?;
        let listed = |name: &String| self.libs.iter().any(|l| self.format.same(l, name));
        let shipped = self.qt_names();
        let importer = |name: &String| shipped.contains(&self.format.key(name));
        if listed(&self.network.lib) && by.iter().all(importer) {
            Ok(())
        } else {
            Err(ConfigError::NotListed("network", "libs"))
        }
    }

    /// A PE table names its API sets and system folder; an ELF table, its system libraries and base.
    fn check_system(&self) -> Result<(), ConfigError> {
        let filled = |v: &str| !v.trim().is_empty();
        match self.format {
            Format::Pe => {
                each("api_sets", &self.api_sets, filled, ConfigError::EmptyValue)?;
                let dir = self.system_dir.as_deref().unwrap_or_default();
                if paths::is_relative_plain(dir) {
                    Ok(())
                } else {
                    Err(ConfigError::NotRelative("system_dir"))
                }
            }
            Format::Elf => system::validate(&self.system, self.base.as_ref()),
        }
    }

    /// The layout's folders must be relative.
    fn check_layout(&self) -> Result<(), ConfigError> {
        let Some(layout) = &self.layout else {
            return Ok(());
        };
        let dirs = [&layout.bin, &layout.lib, &layout.plugins].map(|d| ("layout", d));
        first_failing(&dirs, paths::is_relative_plain, ConfigError::NotRelative)
    }

    /// A worker that speaks needs an engine of this table's format; a quiet one may keep one unused.
    fn check_engine(&self) -> Result<(), ConfigError> {
        match &self.engine {
            Some(engine) => engine.validate(self.format),
            None if self.worker.speaks() => Err(ConfigError::EmptyValue("engine")),
            None => Ok(()),
        }
    }

    /// The engine's parts and build, when the worker ships with them.
    pub(crate) fn speaking(&self) -> Option<&Engine> {
        self.engine.as_ref().filter(|_| self.worker.speaks())
    }

    /// True if `lib` is the compiler runtime's, which ships, so the PC's own copy does not count.
    pub(crate) fn ships_itself(&self, lib: &str) -> bool {
        self.runtime.as_ref().is_some_and(|r| r.owns(lib))
    }

    /// The programs' folder in the stage.
    pub(crate) fn bin(&self) -> PathBuf {
        self.dir(|l| &l.bin)
    }

    /// Qt's libraries' folder in the stage.
    pub(crate) fn lib_dir(&self) -> PathBuf {
        self.dir(|l| &l.lib)
    }

    /// The layout's folder `pick` names, or the stage's root without a layout.
    fn dir(&self, pick: impl Fn(&Layout) -> &String) -> PathBuf {
        let at = |l: &Layout| paths::join_rel(PathBuf::new(), pick(l));
        self.layout.as_ref().map_or_else(PathBuf::new, at)
    }

    /// The copies of Qt's libraries, plugins and QML files from `qt`'s folders to their places in the stage.
    pub(crate) fn qt_files(&self, qt: &QtDirs, qml_dir: &str) -> Vec<Copy> {
        let at = |base: &Path, rel: &str| paths::join_rel(base.to_path_buf(), rel);
        let (lib_dir, plugin_dir) = (self.lib_dir(), self.dir(|l| &l.plugins));
        let qml_to = PathBuf::from(qml_dir);
        let libs = self.libs.iter().map(|l| Copy {
            from: qt.libs.join(l),
            to: lib_dir.join(l),
        });
        let plugins = self.plugins.iter().map(|p| Copy {
            from: at(&qt.plugins, p),
            to: at(&plugin_dir, p),
        });
        let qml = self.qml.iter().map(|q| Copy {
            from: at(&qt.qml, q),
            to: at(&qml_to, q),
        });
        libs.chain(plugins).chain(qml).collect()
    }

    /// The staged paths, by the format's key, of the files the network rule lets import the network library.
    pub(crate) fn importers(&self, qml_dir: &str) -> BTreeSet<String> {
        let by: BTreeSet<String> = self.network.by.iter().map(|b| self.format.key(b)).collect();
        let files = self.qt_files(&QtDirs::default(), qml_dir);
        let allowed = files
            .iter()
            .filter(|c| self.file_key(&c.to).is_some_and(|n| by.contains(&n)));
        allowed.map(|c| self.format.path_key(&c.to)).collect()
    }

    /// The file names, by the format's key, of every listed library, plugin and QML file.
    fn qt_names(&self) -> BTreeSet<String> {
        let name = |p: &String| self.file_key(Path::new(p));
        let lists = self.libs.iter().chain(&self.plugins).chain(&self.qml);
        lists.filter_map(name).collect()
    }

    /// The format's key of `path`'s file name, if it has one.
    fn file_key(&self, path: &Path) -> Option<String> {
        path.file_name()
            .map(|n| self.format.key(&n.to_string_lossy()))
    }
}

#[cfg(test)]
mod tests;
