//! What one system's stage holds that others made, from the sources of its notices, as its list of parts tells it.

use super::crates::{self, Crate};
use super::gather::{QT, Source, filled};
use super::qt::{self, Inside};
use super::table::{Part, Table};
use super::{LicenceError, gather};

/// Everything by others in one system's stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Held {
    /// Each program's package and the crates in it.
    pub programs: Vec<(String, Vec<Crate>)>,
    /// The other parts, in the table's order.
    pub parts: Vec<Shipped>,
}

/// A part that is no crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shipped {
    pub name: String,
    /// Its version, where a table or a tool tells it.
    pub version: Option<String>,
    /// Its licence in the table's words, and where its source is.
    pub licence: String,
    pub source: String,
    /// True for letters, pictures, sounds, words and voices, which run nothing.
    pub data: bool,
    /// The parts inside it, which only Qt's own lists tell.
    pub inside: Vec<Inside>,
}

/// The versions that the tools of this machine tell.
#[derive(Debug, Clone, Default)]
pub(crate) struct Versions {
    /// Rust's.
    pub rust: String,
    /// A staged library, by its path from the program's folder, and the version of the part it belongs to.
    pub libs: Vec<(String, String)>,
}

/// What the stage of `source`'s system holds, by the `table`.
pub(crate) fn held(
    table: &Table,
    source: &Source<'_>,
    versions: &Versions,
) -> Result<Held, LicenceError> {
    gather::refuse_unnoticed(table, source)?;
    let mut programs = Vec::new();
    for tree in &source.trees {
        let crates = crates::shipped(source.metadata, [tree.text.as_str()])?;
        programs.push((tree.package.clone(), crates));
    }
    let (prefix, version) = source.qt;
    let lists = qt::lists(prefix, &table.qt)?;
    let mut inside = qt::inside(&lists, &source.qt_files, &table.qt)?;
    let ours = |p: &&Part| programs.iter().any(|(package, _)| p.covers(package));
    let others = table.parts_on(source.system).filter(|p| !ours(p));
    let part = |p: &Part| {
        let is_qt = p.name.contains(QT);
        let told = versions.libs.iter().find(|(lib, _)| p.covers(lib));
        let told = told.map(|(_, version)| version.clone());
        let rust = (!p.toolchain.is_empty()).then(|| versions.rust.clone());
        Shipped {
            name: p.name.replace(QT, "").trim().to_owned(),
            version: is_qt.then(|| version.to_owned()).or(rust).or(told),
            licence: p.licence.clone(),
            source: filled(&p.source, version),
            data: table.is_data(p),
            inside: if is_qt {
                std::mem::take(&mut inside)
            } else {
                Vec::new()
            },
        }
    };
    let parts = others.map(part).collect();
    Ok(Held { programs, parts })
}
