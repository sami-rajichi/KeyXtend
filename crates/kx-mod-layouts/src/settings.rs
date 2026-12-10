//! The `[layouts]` settings: what the language key shows for each language.

use kx_module_api::{Settings, SettingsError, SettingsSpec, validate_as};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod drop;

/// The longest short name, in letters, so it fits on the language key; a letter's marks count with it.
const MAX_SHORT_LETTERS: usize = 4;
/// The map of short names, by its key in the section, which names a dropped entry.
const SHORT: &str = "short";

/// How the kernel reads the `[layouts]` section: version 1, with the defaults embedded.
pub static SPEC: SettingsSpec = SettingsSpec {
    version: 1,
    defaults: include_str!("../defaults.toml"),
    migrations: &[],
    validate: validate_as::<LayoutsSettings>,
    page: "",
    live: false,
    offers: None,
};

/// The module's settings; every value comes from `defaults.toml` or the user's file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutsSettings {
    /// What the language key shows, by ISO 639 code, such as `ar = "ع"`; others show the code in capitals.
    pub short: BTreeMap<String, String>,
}

impl LayoutsSettings {
    /// The settings in the embedded `defaults.toml`.
    ///
    /// # Errors
    /// `SettingsError::Parse` when the defaults do not parse.
    pub fn from_defaults() -> Result<Self, SettingsError> {
        SPEC.defaults_as()
    }
}

/// Only a section that does not parse is refused; a bad short name is left for `drop_bad`, so the kernel never resets
/// the other languages' names with it (edge case 18).
impl Settings for LayoutsSettings {}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> toml::Table {
        text.parse().unwrap()
    }

    fn with_short(pairs: &[(&str, &str)]) -> toml::Table {
        let short: toml::Table = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), toml::Value::from(*v)))
            .collect();
        toml::Table::from_iter([(SHORT.to_owned(), toml::Value::Table(short))])
    }

    #[test]
    fn the_defaults_validate_and_name_arabic_by_its_letter() {
        assert!(SPEC.is_consistent());
        assert_eq!((SPEC.validate)(&table(SPEC.defaults)), Ok(()));
        let mut s = LayoutsSettings::from_defaults().unwrap();
        assert_eq!(s.short.get("ar").map(String::as_str), Some("ع"));
        assert!(s.drop_bad().is_empty(), "the defaults drop nothing");
    }

    #[test]
    fn one_bad_short_name_never_fails_the_whole_section() {
        let five = "E".repeat(MAX_SHORT_LETTERS + 1);
        for (key, name) in [
            ("ar", "عَرَب"),
            ("AR", "x"),
            ("ar", ""),
            ("ar", "\u{200f}"),
            ("en", five.as_str()),
        ] {
            let t = with_short(&[(key, name), ("fr", "Fr")]);
            assert_eq!(
                validate_as::<LayoutsSettings>(&t),
                Ok(()),
                "{key:?} {name:?}"
            );
        }
    }

    #[test]
    fn a_missing_or_unknown_key_does_not_parse() {
        let parse = |t: &toml::Table| {
            matches!(
                validate_as::<LayoutsSettings>(t),
                Err(SettingsError::Parse(_))
            )
        };
        assert!(parse(&table("")), "short has no default in code");
        assert!(parse(&table("short = {}\njoiner = \" · \"")));
        assert!(
            parse(&table("short = { ar = 1 }")),
            "a name that is no text"
        );
    }
}
