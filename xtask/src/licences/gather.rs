//! Gathers every notice of one system's stage: the list of parts, the crates' texts, those of the parts inside Qt's
//! files, and each part's own.

use std::path::{Path, PathBuf};

use super::table::Table;
use super::{LicenceError, crates, qt, read};
use crate::devtools::paths;

/// What a standard text's file name ends with.
const TEXT: &str = ".txt";
/// What stands for Qt's version in the table's texts, and for its series, the version without its last number.
pub(super) const QT: &str = "{qt}";
const SERIES: &str = "{qt_series}";
/// What comes before a version's last number.
const DOT: char = '.';

/// What the notices are gathered for and from.
#[derive(Debug, Clone)]
pub(crate) struct Source<'a> {
    /// The system's name, as the table names it.
    pub system: &'a str,
    /// The workspace root.
    pub root: &'a Path,
    /// Rust's own folder.
    pub rust: PathBuf,
    /// Qt's folder and version.
    pub qt: (&'a Path, &'a str),
    /// The staged libraries of Qt, by their path in its folder.
    pub qt_files: Vec<String>,
    /// What `cargo metadata` printed.
    pub metadata: &'a str,
    /// What `cargo tree` printed for each program.
    pub trees: Vec<Tree>,
}

/// What `cargo tree` printed for the program of one package.
#[derive(Debug, Clone)]
pub(crate) struct Tree {
    pub package: String,
    pub text: String,
}

/// Every file of the folder of notices, by its name, as the table plans it.
pub(crate) fn gather(
    table: &Table,
    source: &Source<'_>,
) -> Result<Vec<(String, String)>, LicenceError> {
    refuse_unnoticed(table, source)?;
    let standard = |id: &str| {
        let rel = format!("{}/{id}{TEXT}", table.standard);
        read(id, source.root, &rel)
    };
    let names = &table.names;
    let mut files = vec![
        (names.readme.clone(), readme(table, source)),
        (names.crates.clone(), crates_file(table, source, standard)?),
    ];
    let (prefix, _) = source.qt;
    let lists = qt::lists(prefix, &table.qt)?;
    let parts = qt::write(&lists, &source.qt_files, &table.qt, standard)?;
    files.push((names.qt.clone(), parts));
    for part in table.parts_on(source.system) {
        for (name, rel) in &part.files {
            files.push((name.clone(), read(&part.name, source.root, rel)?));
        }
        for (name, rel) in &part.toolchain {
            files.push((name.clone(), read(&part.name, &source.rust, rel)?));
        }
    }
    Ok(files)
}

/// The crates' file, from what cargo named.
fn crates_file(
    table: &Table,
    source: &Source<'_>,
    standard: impl Fn(&str) -> Result<String, LicenceError>,
) -> Result<String, LicenceError> {
    let (rules, standard) = (&table.crates, standard(&table.crates.unnamed)?);
    let mut crates = Vec::new();
    let trees = source.trees.iter().map(|t| t.text.as_str());
    for krate in crates::shipped(source.metadata, trees)? {
        let texts = crates::texts(&krate, rules, source.root, &standard)?;
        crates.push((krate, texts));
    }
    Ok(crates::write(&rules.intro, &crates))
}

/// Fails on an entry of the compiled-in assets that is not ours and whose notice no part on this system has.
pub(super) fn refuse_unnoticed(table: &Table, source: &Source<'_>) -> Result<(), LicenceError> {
    for folder in &table.assets {
        let at = paths::join_rel(source.root.to_path_buf(), folder);
        let gone = |e: std::io::Error| LicenceError::NoText {
            part: folder.clone(),
            why: e.to_string(),
        };
        for entry in std::fs::read_dir(at).map_err(gone)? {
            let name = entry.map_err(gone)?.file_name();
            let part = format!("{folder}/{}", name.to_string_lossy());
            if !table.noticed(source.system, &part) {
                let why = "no part in the table names its notice".to_string();
                return Err(LicenceError::NoText { part, why });
            }
        }
    }
    Ok(())
}

/// The list of parts: what the table says about each that ships on this system.
fn readme(table: &Table, source: &Source<'_>) -> String {
    let mut lines = vec![table.intro.clone()];
    for part in table.parts_on(source.system) {
        lines.push(part.name.clone());
        lines.push(format!("  Licence: {}", part.licence));
        let texts: Vec<&str> = part.names().map(String::as_str).collect();
        if !texts.is_empty() {
            lines.push(format!("  Text: {}", texts.join(", ")));
        }
        lines.push(format!("  Source: {}", part.source));
        lines.extend(part.note.lines().map(|line| format!("  {line}")));
        lines.push(String::new());
    }
    let (_, version) = source.qt;
    filled(&lines.join("\n"), version)
}

/// The table's `text` with Qt's `version` and its series in their places.
pub(super) fn filled(text: &str, version: &str) -> String {
    let series = version
        .rsplit_once(DOT)
        .map_or(version, |(series, _)| series);
    text.replace(SERIES, series).replace(QT, version)
}
