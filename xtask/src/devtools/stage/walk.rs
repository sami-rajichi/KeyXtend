//! The import walk: from the program, the worker with the engine's loaded parts, and every plugin, each library a staged
//! file needs must be a staged one its loader finds, by the name and folders the loader matches, or one every target
//! system has; a library in the libraries' folder that nothing reaches is refused. An ELF file's search folders must
//! start at its own folder (`$ORIGIN`) and stay inside the stage, and it asks for no version its base lacks.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use super::check::key;
use super::os::{Format, OsStage};
use super::{StageConfig, StageError, elf, engine};
use crate::devtools::{DevError, paths};

/// What follows the origin token in a search folder that goes on below it.
const SEP: char = '/';

/// What one staged program or library asks its loader for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Links {
    /// The libraries it needs, by name.
    pub needed: Vec<String>,
    /// Its ELF RUNPATH folders.
    pub runpath: Vec<String>,
    /// Its ELF RPATH folders, which the loader searches only without a RUNPATH.
    pub rpath: Vec<String>,
    /// The versions it asks its ELF libraries for, such as `GLIBC_2.35`, each once.
    pub versions: Vec<String>,
}

impl From<Vec<String>> for Links {
    fn from(needed: Vec<String>) -> Self {
        Self {
            needed,
            ..Self::default()
        }
    }
}

/// Walks the imports from every root, each file guarded, and fails on an import found nowhere or a library in the
/// libraries' folder that nothing imports. The engine's loaded parts are roots, never unused, and the driver resolves
/// for the parts its guard lets import it.
pub(super) fn walk(
    stage: &Path,
    files: &[PathBuf],
    config: &StageConfig,
    read: impl Fn(&Path) -> Result<Links, DevError>,
    in_system: impl Fn(&str) -> bool,
) -> Result<(), DevError> {
    let os = config.os()?;
    let (format, importers) = (os.format, os.importers(&config.qml_dir));
    let (bin, lib_dir) = (os.bin(), os.lib_dir());
    let driver = os.speaking().and_then(|e| e.driver.as_ref());
    let found = |lib: &str| {
        is_api_set(lib, &os.api_sets)
            || os.system.keys().any(|s| format.same(s, lib))
            || (in_system(lib) && !os.ships_itself(lib))
            || driver.is_some_and(|d| format.same(&d.lib, lib))
    };
    let resolves = |lib: &str| paths::is_plain_name(lib) && found(lib);
    let guarded = |file: &Path| {
        let links = read(&stage.join(file))?;
        guard(file, &links.needed, os, &importers)?;
        if let Some(base) = &os.base {
            base.guard(file, &links.versions)?;
        }
        if let Some(xcb) = os.xcb.as_ref().filter(|x| !x.holds(file, &lib_dir)) {
            xcb.guard(&links.needed, &lib_dir, |f| read(&stage.join(f)))?;
        }
        if let Some(d) = driver {
            engine::guard(file, &links.needed, d, &bin)?;
        }
        Ok((search(os, file, &links)?, links.needed))
    };
    let staged = by_key(files.iter().filter(|f| format.is_lib(f)), format);
    let find = |dirs: &[PathBuf], lib: &str| locate(&staged, format, dirs, lib);
    let mut reached = closure(roots(files, config, os), find, guarded, resolves)?;
    if let Some(engine) = os.speaking() {
        let loaded = engine.loaded.iter();
        reached.extend(loaded.map(|l| format.path_key(&bin.join(l))));
    }
    let libs = by_key(files.iter().filter(|f| in_lib_dir(f, os)), format);
    match libs.iter().find(|(lib, _)| !reached.contains(*lib)) {
        Some((_, unused)) => Err(StageError::Unused(paths::text(unused)).into()),
        None => Ok(()),
    }
}

/// `files` by `format`'s key of their stage-relative path.
fn by_key<'a>(
    files: impl Iterator<Item = &'a PathBuf>,
    format: Format,
) -> BTreeMap<String, PathBuf> {
    files.map(|f| (format.path_key(f), f.clone())).collect()
}

/// True if the stage-relative `file` is a library directly in `os`'s libraries' folder.
fn in_lib_dir(file: &Path, os: &OsStage) -> bool {
    file.parent() == Some(os.lib_dir().as_path()) && os.format.is_lib(file)
}

/// Where the walk starts: the program, the worker and the engine's loaded parts when they ship, and every library
/// outside the libraries' folder, which Qt loads as a plugin.
fn roots(files: &[PathBuf], config: &StageConfig, os: &OsStage) -> Vec<PathBuf> {
    let plugin = |f: &&PathBuf| os.format.is_lib(f) && !in_lib_dir(f, os);
    let plugins = files.iter().filter(plugin).cloned();
    let worker = os.worker.ships().then(|| config.worker_program());
    let engine = os.speaking().into_iter().flat_map(|e| &e.loaded);
    let starts: BTreeSet<String> = worker
        .into_iter()
        .chain(engine.cloned())
        .map(|s| os.format.path_key(&os.bin().join(s)))
        .collect();
    let started = files
        .iter()
        .filter(|f| starts.contains(&os.format.path_key(f)))
        .cloned();
    std::iter::once(os.bin().join(config.program()))
        .chain(started)
        .chain(plugins)
        .collect()
}

/// The stage folders the loader searches for `file`'s libraries: a PE file's program folder, or an ELF file's RUNPATH,
/// else its RPATH. Every ELF folder, searched or not, must start at the file's own folder and stay inside the stage.
/// X11's helper libraries name none; the file that needs them loads them all from the libraries' folder (`xcb.rs`).
fn search(os: &OsStage, file: &Path, links: &Links) -> Result<Vec<PathBuf>, DevError> {
    if os.format == Format::Pe {
        return Ok(vec![os.bin()]);
    }
    let dir = os.lib_dir();
    if os.xcb.as_ref().is_some_and(|x| x.holds(file, &dir)) {
        return Ok(vec![dir]);
    }
    let place = |entry: &String| {
        origin(file, entry).ok_or_else(|| {
            let (by, path) = (paths::text(file), entry.clone());
            DevError::from(StageError::RunPath { by, path })
        })
    };
    for entry in links.runpath.iter().chain(&links.rpath) {
        place(entry)?;
    }
    let used = if links.runpath.is_empty() {
        &links.rpath
    } else {
        &links.runpath
    };
    used.iter().map(place).collect()
}

/// The stage folder the search entry `entry` of the stage-relative `file` names, if it starts at the file's own folder
/// and stays inside the stage.
fn origin(file: &Path, entry: &str) -> Option<PathBuf> {
    let rest = elf::ORIGIN.iter().find_map(|o| entry.strip_prefix(o))?;
    if !(rest.is_empty() || rest.starts_with(SEP)) {
        return None;
    }
    let mut dir: Vec<_> = file.parent()?.iter().map(ToOwned::to_owned).collect();
    for part in Path::new(rest).components() {
        match part {
            Component::ParentDir => {
                dir.pop()?;
            }
            Component::Normal(name) => dir.push(name.to_owned()),
            Component::RootDir | Component::CurDir => {}
            Component::Prefix(_) => return None,
        }
    }
    Some(dir.iter().collect())
}

/// Fails if `file` imports the network library, named in any letter case, but is not one of the staged files the rule
/// of `os` allows.
fn guard(
    file: &Path,
    imports: &[String],
    os: &OsStage,
    importers: &BTreeSet<String>,
) -> Result<(), DevError> {
    let allowed = importers.contains(&os.format.path_key(file));
    match imports.iter().find(|lib| key(lib) == key(&os.network.lib)) {
        Some(lib) if !allowed => Err(StageError::NetworkImport {
            by: paths::text(file),
            lib: lib.clone(),
        }
        .into()),
        _ => Ok(()),
    }
}

/// True if `lib` names a Windows API set by one of `prefixes`.
pub(super) fn is_api_set(lib: &str, prefixes: &[String]) -> bool {
    let lib = key(lib);
    prefixes.iter().any(|p| lib.starts_with(&key(p)))
}

/// The key and path of the staged library `lib` in the first of `dirs` that holds it, with its folders and name
/// matched as `format`'s loader matches them.
fn locate(
    staged: &BTreeMap<String, PathBuf>,
    format: Format,
    dirs: &[PathBuf],
    lib: &str,
) -> Option<(String, PathBuf)> {
    if !paths::is_plain_name(lib) {
        return None;
    }
    let at = |dir: &PathBuf| staged.get_key_value(&format.path_key(&dir.join(lib)));
    let (key, path) = dirs.iter().find_map(at)?;
    Some((key.clone(), path.clone()))
}

/// Walks the imports from `roots`, by stage-relative path; `read` gives a file's search folders and needed libraries,
/// and `find` the key and path of the staged library a folder list holds. Returns the keys of the libraries reached,
/// or the first import found nowhere.
fn closure(
    roots: Vec<PathBuf>,
    find: impl Fn(&[PathBuf], &str) -> Option<(String, PathBuf)>,
    read: impl Fn(&Path) -> Result<(Vec<PathBuf>, Vec<String>), DevError>,
    resolves: impl Fn(&str) -> bool,
) -> Result<BTreeSet<String>, DevError> {
    let mut reached = BTreeSet::new();
    let mut queue = roots;
    while let Some(file) = queue.pop() {
        let (dirs, needed) = read(&file)?;
        for lib in needed {
            if let Some((key, staged)) = find(&dirs, &lib) {
                if reached.insert(key) {
                    queue.push(staged);
                }
            } else if !resolves(&lib) {
                let by = paths::text(&file);
                return Err(StageError::Unresolved { by, lib }.into());
            }
        }
    }
    Ok(reached)
}
