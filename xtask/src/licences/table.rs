//! The table of notices, `xtask/notices.toml`: which parts ship where, where each notice is kept, and what a licence
//! expression of Qt's lists needs.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::LicenceError;
use crate::devtools::paths;
use crate::devtools::stage::Host;

/// The table, compiled in.
const TABLE: &str = include_str!("../../notices.toml");
/// What stands for any ending in a covered path.
const ANY: char = '*';
/// How a covered path ends that stands for a whole folder.
const FOLDER: &str = "/*";

/// Every notice that ships and how each is found.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    /// The folder of the notices, beside the program.
    pub folder: String,
    /// The folder of the standard licence texts, under the workspace root.
    pub standard: String,
    /// Folders whose every entry ships inside the app.
    pub assets: Vec<String>,
    /// Their entries that are our own work.
    #[serde(default)]
    pub ours: Vec<String>,
    /// What the list of parts says first.
    pub intro: String,
    /// The gathered files' names.
    pub names: Names,
    /// How the crates' texts are found.
    pub crates: CrateRules,
    /// How the texts of the parts inside Qt's files are found.
    pub qt: QtRules,
    /// The parts, in the order the list shows them.
    pub parts: Vec<Part>,
}

/// The names of the gathered files.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Names {
    /// The list of parts.
    pub readme: String,
    /// The crates and their texts.
    pub crates: String,
    /// The parts inside Qt's files and their texts.
    pub qt: String,
}

/// How a crate's licence texts are found.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CrateRules {
    /// What the crates' file says first.
    pub intro: String,
    /// How the names of licence files start.
    pub files: Vec<String>,
    /// What the name of a file holds whose licence we do not take.
    pub not_taken: Vec<String>,
    /// The licence whose standard text stands in for a crate without a file.
    pub unnamed: String,
    /// Our own copies, under the workspace root, for the crates without either.
    pub ours: BTreeMap<String, String>,
}

/// How the parts inside Qt's files are found.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QtRules {
    /// What the file of Qt's parts says first.
    pub intro: String,
    /// The folder, under Qt's, of its own lists.
    pub lists: String,
    /// How the names of those lists end.
    pub ending: String,
    /// What the name of a part holds.
    pub marks: Vec<String>,
    /// What the lists write where they know nothing.
    pub unknown: Vec<String>,
    /// The texts each licence expression needs.
    pub takes: BTreeMap<String, Vec<String>>,
}

/// One part that ships.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    /// Its name.
    pub name: String,
    /// Its licence, in words.
    pub licence: String,
    /// Where its source is.
    pub source: String,
    /// The systems it ships on; all when empty.
    #[serde(default)]
    pub systems: Vec<String>,
    /// Its notice: each file's name in the folder, and its place under the workspace root.
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    /// The same for a place under Rust's own folder.
    #[serde(default)]
    pub toolchain: BTreeMap<String, String>,
    /// The staged files it accounts for, by their path from the program's folder.
    #[serde(default)]
    pub covers: Vec<String>,
    /// The entries of the asset folders its notice is for, under the workspace root.
    #[serde(default)]
    pub assets: Vec<String>,
    /// What else the list says about it.
    #[serde(default)]
    pub note: String,
}

impl Part {
    /// True if this part ships on `system`.
    fn ships_on(&self, system: &str) -> bool {
        self.systems.is_empty() || self.systems.iter().any(|s| s == system)
    }

    /// Fails, saying why, on a blank word, a system without a stage, and a part without a file that covers none.
    fn check(&self) -> Result<(), String> {
        let words = [&self.name, &self.licence, &self.source];
        let mut words = words.into_iter().chain(&self.covers);
        if words.any(|w| w.trim().is_empty()) {
            return Err(format!("the part {:?} has a blank word", self.name));
        }
        let known = |s: &String| Host::ALL.iter().any(|h| h.name() == s);
        if !self.systems.iter().all(known) {
            return Err(format!("the part {:?} names an unknown system", self.name));
        }
        if self.names().next().is_none() && self.covers.is_empty() {
            return Err(format!("the part {:?} names no file", self.name));
        }
        Ok(())
    }

    /// The names of its files in the folder of notices.
    pub(crate) fn names(&self) -> impl Iterator<Item = &String> {
        self.files.keys().chain(self.toolchain.keys())
    }

    /// True if the staged `path`, with `/` between its folders, is one this part accounts for.
    pub(super) fn covers(&self, path: &str) -> bool {
        self.covers.iter().any(|c| matches(c, path))
    }

    /// True if its notice is for the asset `entry`: one of its files is it or lies in it, or its `assets` name it.
    pub(super) fn notices(&self, entry: &str) -> bool {
        let inside = format!("{entry}/");
        let mut files = self.files.values();
        files.any(|f| *f == entry || f.starts_with(&inside))
            || self.assets.iter().any(|a| matches(a, entry))
    }
}

/// True if `path` is `pattern`, in any letter case, where a closing `*` stands for any ending.
fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, path) = (pattern.to_lowercase(), path.to_lowercase());
    match pattern.strip_suffix(ANY) {
        Some(start) => path.starts_with(start),
        None => path == pattern,
    }
}

impl Table {
    /// The project's table.
    pub(crate) fn load() -> Result<Self, LicenceError> {
        Self::parse(TABLE)
    }

    /// Reads and checks the table in `text`.
    pub(super) fn parse(text: &str) -> Result<Self, LicenceError> {
        let bad = |why: String| LicenceError::Table(why);
        let table: Self = toml::from_str(text).map_err(|e| bad(e.to_string()))?;
        table.check().map_err(bad)?;
        Ok(table)
    }

    /// Fails, saying why, on a name that is not plain or that two files share, a place outside its folder, an empty
    /// rule, and a part that neither holds nor covers a file.
    fn check(&self) -> Result<(), String> {
        let (names, qt) = (&self.names, &self.qt);
        if !paths::is_plain_name(&self.folder) {
            return Err(format!("{:?} is not one plain name", self.folder));
        }
        let gathered = [&names.readme, &names.crates, &names.qt];
        let mut seen = BTreeSet::new();
        for name in gathered
            .into_iter()
            .chain(self.parts.iter().flat_map(Part::names))
        {
            if !paths::is_plain_name(name) || !seen.insert(name.to_lowercase()) {
                return Err(format!("{name:?} is not a plain name of one file"));
            }
        }
        let own = self
            .parts
            .iter()
            .flat_map(|p| p.files.values().chain(p.toolchain.values()));
        let places = own.chain(self.crates.ours.values()).chain(&self.assets);
        let assets = self
            .ours
            .iter()
            .chain(self.parts.iter().flat_map(|p| &p.assets));
        let mut places = places.chain([&self.standard, &qt.lists]).chain(assets);
        let plain = |p: &String| paths::is_relative_plain(p.strip_suffix(ANY).unwrap_or(p));
        if let Some(place) = places.find(|p| !plain(p)) {
            return Err(format!("{place:?} is not a relative path"));
        }
        let blank = |v: &String| v.trim().is_empty();
        let words = [
            &self.crates.files,
            &self.crates.not_taken,
            &qt.marks,
            &qt.unknown,
        ];
        let mut lists = words.into_iter().chain(qt.takes.values());
        if lists.any(|l| l.is_empty() || l.iter().any(blank)) {
            return Err("a list of words or texts is empty".to_string());
        }
        self.parts.iter().try_for_each(Part::check)
    }

    /// The parts that ship on `system`.
    pub(crate) fn parts_on(&self, system: &str) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(move |p| p.ships_on(system))
    }

    /// The name of every file the folder of notices holds on `system`.
    pub(crate) fn planned(&self, system: &str) -> Vec<String> {
        let names = &self.names;
        let gathered = [&names.readme, &names.crates, &names.qt].into_iter();
        let own = self.parts_on(system).flat_map(Part::names);
        gathered.chain(own).cloned().collect()
    }

    /// True if a part that ships on `system` accounts for the staged `path`, from the program's folder.
    pub(crate) fn covers(&self, system: &str, path: &str) -> bool {
        self.parts_on(system).any(|p| p.covers(path))
    }

    /// True if `part` runs nothing: its notice lies among the assets, or it is a whole folder beside the program.
    pub(super) fn is_data(&self, part: &Part) -> bool {
        let mut files = part.files.values();
        let mut covers = part.covers.iter();
        !part.assets.is_empty()
            || files.any(|f| self.entry(f).is_some())
            || covers.any(|c| c.ends_with(FOLDER))
    }

    /// The entry of the asset folders that the file at `path` is or lies in, if any.
    pub(super) fn entry<'p>(&self, path: &'p str) -> Option<&'p str> {
        let folder = self.assets.iter().find_map(|folder| {
            let rest = path.strip_prefix(folder.as_str())?.strip_prefix('/')?;
            Some(path.len() - rest.len())
        })?;
        let end = path[folder..].find('/').map_or(path.len(), |n| folder + n);
        Some(&path[..end])
    }

    /// True if the asset `entry` is our own work.
    pub(super) fn is_ours(&self, entry: &str) -> bool {
        self.ours.iter().any(|o| o == entry)
    }

    /// True if the asset `entry` is ours, or a part that ships on `system` has its notice.
    pub(crate) fn noticed(&self, system: &str, entry: &str) -> bool {
        self.is_ours(entry) || self.parts_on(system).any(|p| p.notices(entry))
    }
}
