//! winget's listing table and its texts, from the folder the dist table names, with the checks that keep each value
//! within winget's rules.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::devtools::paths::{self, is_plain_name};
use crate::dist::config::TAG;

/// The table's and the texts' files in that folder.
const LISTING: &str = "listing.toml";
const TEXTS: &str = "texts.toml";
/// What stands for a file's kind and the schema in its address, the id and a locale in a file's name, and the full
/// powers switch in a text.
pub(super) const KIND: &str = "{kind}";
pub(super) const SCHEMA: &str = "{schema}";
pub(super) const ID: &str = "{id}";
pub(super) const LOCALE: &str = "{locale}";
pub(super) const SWITCH: &str = "{switch}";
/// What joins the id's parts.
pub(super) const DOT: char = '.';

/// `listing.toml`: every fixed value of the listing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Listing {
    pub schema: String,
    pub schema_url: String,
    pub identifier: String,
    pub moniker: String,
    /// Each language's winget locale.
    pub locales: BTreeMap<String, String>,
    /// The folder under the out folder, and winget-pkgs' root in it.
    pub out: String,
    pub root: String,
    pub files: Files,
    /// A release's page and the privacy policy's, each after the repository's address.
    pub release: String,
    pub privacy: String,
    /// winget's name of each processor list of the installer.
    pub arch: BTreeMap<String, String>,
    pub most_tags: usize,
    pub id_parts: [usize; 2],
    pub id_part: usize,
    pub installer: Installer,
    /// Each field's fewest and most characters.
    pub limits: BTreeMap<String, [usize; 2]>,
}

/// The files' names.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Files {
    pub version: String,
    pub installer: String,
    pub locale: String,
}

/// The installer's fixed fields.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Installer {
    #[serde(rename = "type")]
    pub kind: String,
    pub scope: String,
    pub elevation: String,
    pub upgrade: String,
    pub modes: Vec<String>,
    pub unsupported: Vec<String>,
    pub platform: Vec<String>,
}

/// One language's texts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    pub license: String,
    pub short: String,
    pub description: String,
    pub tags: Vec<String>,
}

/// Each language's texts.
pub(crate) type Texts = BTreeMap<String, Text>;

/// Reads and checks the table and the texts in `dir` for `languages`, or says what fails.
pub(crate) fn read(dir: &Path, languages: &[String]) -> Result<(Listing, Texts), String> {
    let listing = Listing::load(dir)?;
    let texts: Texts = toml::from_str(&body(&dir.join(TEXTS))?).map_err(|e| e.to_string())?;
    listing.check(languages)?;
    check_texts(&texts, languages)?;
    Ok((listing, texts))
}

/// The text of `file`, or why it did not read.
fn body(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", paths::text(file)))
}

impl Listing {
    /// Reads the table in `dir`, without its checks.
    pub(crate) fn load(dir: &Path) -> Result<Self, String> {
        toml::from_str(&body(&dir.join(LISTING))?).map_err(|e| e.to_string())
    }

    /// winget's locale for the language `lang`.
    pub(crate) fn locale(&self, lang: &str) -> Result<&String, String> {
        let locale = self.locales.get(lang);
        locale.ok_or_else(|| format!("no locale for {lang}"))
    }

    /// Refuses an id winget would not take, a language without a locale, a name or address without its places, and
    /// limits that hold nothing.
    pub(crate) fn check(&self, languages: &[String]) -> Result<(), String> {
        self.check_id()?;
        if !same_keys(&self.locales, languages) {
            return Err(format!("locales must name exactly {languages:?}"));
        }
        let names = [&self.out, &self.root];
        if !names.iter().all(|n| is_plain_name(n)) {
            return Err("out and root must be plain names".into());
        }
        let places = [
            (&self.schema_url, &[KIND, SCHEMA][..]),
            (&self.files.version, &[ID]),
            (&self.files.installer, &[ID]),
            (&self.files.locale, &[ID, LOCALE]),
            (&self.release, &[TAG]),
        ];
        if let Some((what, _)) = places
            .iter()
            .find(|(v, p)| !p.iter().all(|p| v.contains(p)))
        {
            return Err(format!("{what} lacks one of its places"));
        }
        if self.limits.values().any(|[low, high]| low > high) || self.most_tags == 0 {
            return Err("a limit holds nothing".into());
        }
        if self.installer.modes.is_empty() {
            return Err("installer.modes is empty".into());
        }
        Ok(())
    }

    /// The id's parts, as many as winget takes, each a plain name without spaces and short enough.
    fn check_id(&self) -> Result<(), String> {
        let parts: Vec<&str> = self.identifier.split(DOT).collect();
        let [fewest, most] = self.id_parts;
        let plain = |p: &&str| {
            p.chars().count() <= self.id_part
                && is_plain_name(p)
                && !p.contains(char::is_whitespace)
        };
        if !(fewest..=most).contains(&parts.len()) || !parts.iter().all(plain) {
            return Err(format!("{} is not an id winget takes", self.identifier));
        }
        Ok(())
    }
}

/// Every language has its texts, with the id and the switch in its description, and no other language has any.
pub(super) fn check_texts(texts: &Texts, languages: &[String]) -> Result<(), String> {
    if !same_keys(texts, languages) {
        return Err(format!("the texts must be in exactly {languages:?}"));
    }
    match texts
        .iter()
        .find(|(_, t)| ![ID, SWITCH].iter().all(|p| t.description.contains(p)))
    {
        Some((lang, _)) => Err(format!(
            "the {lang} description must name {ID} and {SWITCH}"
        )),
        None => Ok(()),
    }
}

/// True when `map` holds exactly the `keys`.
fn same_keys<T>(map: &BTreeMap<String, T>, keys: &[String]) -> bool {
    map.len() == keys.len() && keys.iter().all(|k| map.contains_key(k))
}
