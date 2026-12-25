//! The notices of the parts that something else than the app shows, as the website does with the app's letters and signs.

use std::collections::BTreeSet;
use std::path::Path;

use super::table::{Part, Table};
use super::{LicenceError, read};

/// A notice as its makers wrote it, and the parts it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Notice {
    /// The parts' names, and their licence.
    pub names: Vec<String>,
    pub licence: String,
    pub text: String,
}

/// The notices of the parts that the files at `paths` belong to, in the table's order, each text once. A file outside
/// the table's asset folders is no part of the app's, and one of our own needs no notice.
pub(crate) fn notices<'a>(
    table: &Table,
    root: &Path,
    paths: impl IntoIterator<Item = &'a String>,
) -> Result<Vec<Notice>, LicenceError> {
    let entries: BTreeSet<&str> = paths.into_iter().filter_map(|p| table.entry(p)).collect();
    let others = entries.iter().filter(|e| !table.is_ours(e));
    for entry in others {
        if !table.parts.iter().any(|p| p.notices(entry)) {
            let why = format!("no part in the table names the notice of {entry}");
            return Err(LicenceError::Table(why));
        }
    }
    let mut all: Vec<Notice> = Vec::new();
    let shown = |p: &&Part| entries.iter().any(|e| p.notices(e));
    for part in table.parts.iter().filter(shown) {
        for rel in part.files.values() {
            let text = read(&part.name, root, rel)?;
            match all.iter_mut().find(|n| n.text == text) {
                Some(same) => same.names.push(part.name.clone()),
                None => all.push(Notice {
                    names: vec![part.name.clone()],
                    licence: part.licence.clone(),
                    text,
                }),
            }
        }
    }
    Ok(all)
}
