//! The compiled-in languages Translate offers (`langs.toml`): each one's code and its own name, checked once. A bad
//! table offers no language; it never panics.

use std::sync::LazyLock;

use serde::Deserialize;
use thiserror::Error;

use crate::link::tag_ok;

/// The table, read and checked at its first use.
static TABLE: LazyLock<Result<Langs, LangError>> =
    LazyLock::new(|| Langs::parse(include_str!("../langs.toml")));

/// The compiled-in languages, read and checked once.
///
/// # Errors
/// The table's first fault; Translate then offers no language.
pub(crate) fn langs() -> Result<&'static Langs, &'static LangError> {
    TABLE.as_ref()
}

/// The table's own code for `code`, in any letter case, when Translate offers that language; `None` otherwise.
pub(crate) fn offered(code: &str) -> Option<&'static str> {
    langs().ok()?.get(code).map(|l| l.code.as_str())
}

/// Why a language table was refused.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub(crate) enum LangError {
    /// The text is not a table of languages.
    #[error("the language table does not parse: {0}")]
    Parse(String),
    /// It lists no language.
    #[error("the language table lists no language")]
    Empty,
    /// A code is not a language tag, or another row's in any case.
    #[error("a language code is not a tag or is listed twice")]
    Code,
    /// A name is blank.
    #[error("a language's name is blank")]
    Name,
}

/// One language Translate offers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lang {
    /// The code `translate_to` holds.
    pub code: String,
    /// The language's own name.
    pub name: String,
}

/// The table's rows, in order.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rows {
    /// The languages.
    langs: Vec<Lang>,
}

/// The checked languages, in the table's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Langs(Vec<Lang>);

impl Langs {
    /// Reads and checks a language table.
    ///
    /// # Errors
    /// The first fault found.
    pub(crate) fn parse(text: &str) -> Result<Self, LangError> {
        let rows: Rows = toml::from_str(text).map_err(|e| LangError::Parse(e.to_string()))?;
        if rows.langs.is_empty() {
            return Err(LangError::Empty);
        }
        for (at, lang) in rows.langs.iter().enumerate() {
            let mut before = rows.langs.iter().take(at);
            if !tag_ok(&lang.code) || before.any(|l| l.code.eq_ignore_ascii_case(&lang.code)) {
                return Err(LangError::Code);
            }
            if lang.name.trim().is_empty() {
                return Err(LangError::Name);
            }
        }
        Ok(Self(rows.langs))
    }

    /// The languages, in the table's order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &Lang> {
        self.0.iter()
    }

    /// The language `code` names, in any letter case.
    #[must_use]
    pub(crate) fn get(&self, code: &str) -> Option<&Lang> {
        self.0.iter().find(|l| l.code.eq_ignore_ascii_case(code))
    }
}

#[cfg(test)]
mod tests;
