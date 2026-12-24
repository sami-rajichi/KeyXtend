//! The notices of the Rust crates inside our programs: the crates cargo names for this system, each with the licence
//! texts its package holds, and every text once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::table::CrateRules;
use super::texts::Texts;
use super::{LicenceError, read};

/// Cargo's arguments that list what a package's program holds, one crate a line: no build tools and no macros.
pub(crate) const TREE: [&str; 9] = [
    "tree",
    "--locked",
    "--edges",
    "normal,no-proc-macro",
    "--prefix",
    "none",
    "--format",
    "{p}",
    "--package",
];

/// One crate by another that a program holds.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Crate {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Its licence expression.
    pub licence: String,
    /// The folder of its package.
    pub dir: PathBuf,
}

/// What `cargo metadata` says about every package.
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

/// One package there; only one by another has a `source`.
#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    license: Option<String>,
    source: Option<String>,
    manifest_path: PathBuf,
}

/// The crates by others that the texts of cargo's `trees` name, each once and by name, looked up in `cargo metadata`'s
/// `json`.
pub(super) fn shipped<'a>(
    json: &str,
    trees: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<Crate>, LicenceError> {
    let metadata: Metadata =
        serde_json::from_str(json).map_err(|e| LicenceError::Table(e.to_string()))?;
    let known = metadata.packages.iter();
    let known: BTreeMap<_, _> = known.map(|p| ((&*p.name, &*p.version), p)).collect();
    let mut found = BTreeSet::new();
    for line in trees.into_iter().flat_map(str::lines) {
        // A line is `name v1.2.3`, then a folder or a mark.
        let mut words = line.split_whitespace();
        let (Some(name), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        let version = version.trim_start_matches('v');
        let package = known.get(&(name, version)).ok_or_else(|| {
            let why = "cargo metadata does not know it".to_string();
            refused(name, version, why)
        })?;
        if package.source.is_some() {
            found.insert(package.krate());
        }
    }
    Ok(found.into_iter().collect())
}

impl Package {
    /// This package as a crate a program holds.
    fn krate(&self) -> Crate {
        let dir = self.manifest_path.parent().unwrap_or(Path::new(""));
        Crate {
            name: self.name.clone(),
            version: self.version.clone(),
            licence: self.license.clone().unwrap_or_default(),
            dir: dir.to_path_buf(),
        }
    }
}

/// The refusal of the crate `name` of `version`.
fn refused(name: &str, version: &str, why: String) -> LicenceError {
    let part = format!("the crate {name} {version}");
    LicenceError::NoText { part, why }
}

/// The licence texts of `krate`: its package's own files, else the `standard` text where it offers the licence that
/// names no author, else our copy under `root`; one with none is refused.
pub(super) fn texts(
    krate: &Crate,
    rules: &CrateRules,
    root: &Path,
    standard: &str,
) -> Result<Vec<String>, LicenceError> {
    let gone = |why: String| refused(&krate.name, &krate.version, why);
    let mut held = Vec::new();
    for file in files(&krate.dir, rules).map_err(|e| gone(e.to_string()))? {
        let bytes = std::fs::read(&file).map_err(|e| gone(e.to_string()))?;
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        if !text.trim().is_empty() {
            held.push(text);
        }
    }
    if !held.is_empty() {
        return Ok(held);
    }
    if offers(&krate.licence, &rules.unnamed) {
        return Ok(vec![standard.to_string()]);
    }
    match rules.ours.get(&krate.name) {
        Some(rel) => {
            let part = format!("the crate {} {}", krate.name, krate.version);
            Ok(vec![read(&part, root, rel)?])
        }
        None => Err(gone(format!("its package holds none ({})", krate.licence))),
    }
}

/// True if the licence expression `offers` this one alone as a choice.
fn offers(licence: &str, one: &str) -> bool {
    let choices = licence.split(" OR ").flat_map(|l| l.split('/'));
    !licence.contains(" AND ") && choices.map(str::trim).any(|l| l == one)
}

/// The licence files in the package's folder `dir`, and those in a folder named like one, sorted.
fn files(dir: &Path, rules: &CrateRules) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if !rules.files.iter().any(|f| name.starts_with(f.as_str())) {
            continue;
        }
        if path.is_dir() {
            for inner in std::fs::read_dir(&path)? {
                found.push(inner?.path());
            }
        } else if !rules.not_taken.iter().any(|n| name.contains(n.as_str())) {
            found.push(path);
        }
    }
    found.retain(|f| f.is_file());
    found.sort();
    Ok(found)
}

/// The crates' file: `intro`, each crate with its licence and the numbers of its texts, then the texts.
pub(super) fn write(intro: &str, crates: &[(Crate, Vec<String>)]) -> String {
    let mut texts = Texts::default();
    let mut lines = vec![intro.to_string()];
    for (krate, held) in crates {
        let mut words = vec![format!(
            "{} {}: {}",
            krate.name, krate.version, krate.licence
        )];
        let mut numbers: Vec<usize> = held.iter().map(|t| texts.number(t)).collect();
        numbers.dedup();
        words.extend(numbers.iter().map(|n| format!("[{n}]")));
        lines.push(words.join(" "));
    }
    lines.join("\n") + "\n" + &texts.write()
}
