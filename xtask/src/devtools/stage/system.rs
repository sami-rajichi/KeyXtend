//! What a Linux stage may ask of the system it runs on: the libraries the table lists, each with the packages that bring
//! it, in versions its base has, the oldest Linux it must start on (ADR-0112).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::StageError;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths;

/// What separates a version family's name from its number, as in `GLIBC_2.35`.
const FAMILY_SEP: char = '_';
/// What separates a version's numbers.
const DOT: char = '.';

/// The system's libraries, each with its package's names on the Linuxes a `.deb` serves, newest name first.
pub(crate) type System = BTreeMap<String, Vec<String>>;

/// The oldest Linux the stage must start on, which is the one that builds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Base {
    /// Its name, as the refusal says it.
    pub name: String,
    /// The newest version its libraries have, by version family.
    pub newest: BTreeMap<String, String>,
    /// The versions they offer programs that a word names instead of a number, as `CXXABI_TM_1`; the C library's
    /// `GLIBC_PRIVATE` is for its own parts, so it is never one.
    pub named: Vec<String>,
}

impl Base {
    /// Rejects a base without a name or a family, a newest version that is not dotted numbers, and a named one that is a
    /// number or of no family here.
    fn validate(&self) -> Result<(), ConfigError> {
        const NAME: &str = "base";
        first_failing(
            &[(NAME, &self.name)],
            |v| !v.trim().is_empty(),
            ConfigError::EmptyValue,
        )?;
        if self.newest.is_empty() {
            return Err(ConfigError::EmptyList(NAME));
        }
        if self.newest.keys().any(|f| f.trim().is_empty()) {
            return Err(ConfigError::BlankEntry(NAME));
        }
        if self.newest.values().any(|v| numbers(v).is_none()) {
            return Err(ConfigError::Lacks(NAME, "dotted numbers"));
        }
        let word = |v: &String| {
            self.judged(v)
                .is_some_and(|(v, _)| !v.is_empty() && numbers(v).is_none())
        };
        if !self.named.iter().all(word) {
            return Err(ConfigError::Lacks(NAME, "words of its families"));
        }
        Ok(())
    }

    /// Refuses the staged `file` when one of the `versions` it asks for is not one this system offers programs.
    pub(super) fn guard(&self, file: &Path, versions: &[String]) -> Result<(), StageError> {
        match versions.iter().find(|v| self.lacks(v)) {
            Some(version) => Err(StageError::TooNew {
                by: paths::text(file),
                version: version.clone(),
                base: self.name.clone(),
            }),
            None => Ok(()),
        }
    }

    /// True if `version` is newer than its family's newest here, or is a word that `named` does not list; a family off
    /// the table is not judged.
    fn lacks(&self, version: &str) -> bool {
        self.judged(version)
            .is_some_and(|(asked, newest)| match numbers(asked) {
                Some(asked) => Some(asked) > numbers(newest),
                None => !self.named.iter().any(|v| v == version),
            })
    }

    /// What follows the family's name in `version`, then that family's newest here; `None` for a family off the table.
    fn judged<'a>(&'a self, version: &'a str) -> Option<(&'a str, &'a str)> {
        self.newest.iter().find_map(|(family, newest)| {
            let of = version.strip_prefix(family)?.strip_prefix(FAMILY_SEP)?;
            Some((of, newest.as_str()))
        })
    }
}

/// Rejects a table with no library, a library or package that is no plain name, a library with no package, and a table
/// with no valid base.
pub(super) fn validate(system: &System, base: Option<&Base>) -> Result<(), ConfigError> {
    const NAME: &str = "system";
    if system.is_empty() {
        return Err(ConfigError::EmptyList(NAME));
    }
    if system.values().any(Vec::is_empty) {
        return Err(ConfigError::Lacks(NAME, "a package for each library"));
    }
    let mut names = system.keys().chain(system.values().flatten());
    if !names.all(|n| paths::is_plain_name(n)) {
        return Err(ConfigError::NotPlain(NAME));
    }
    base.ok_or(ConfigError::EmptyValue("base"))?.validate()
}

/// The numbers of the dotted version `text`; none when a part is no number.
fn numbers(text: &str) -> Option<Vec<u32>> {
    text.split(DOT).map(|n| n.parse().ok()).collect()
}

#[cfg(test)]
mod tests;
