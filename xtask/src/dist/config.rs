//! The packages' settings from `[workspace.metadata.dist]`, and the checks that keep them plain and complete.

use std::collections::BTreeMap;

use serde::Deserialize;

pub(crate) use self::install::Install;
pub(crate) use self::linux::{Linux, Oldest};
pub(crate) use self::parts::{Helper, Inno, Pages, Person, Uninstall, Wizard};
pub(crate) use self::release::{Release, SYSTEM};
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths::{SEP, is_plain_name, is_relative_plain};

/// What stands for the product's name and the version in a name or a tag.
pub(crate) const PRODUCT: &str = "{product}";
pub(crate) const VERSION: &str = "{version}";
/// What stands for a release's tag and its file in a web address.
pub(crate) const TAG: &str = "{tag}";
const FILE: &str = "{file}";
/// The characters a GUID holds beside its hex digits, and its length.
const GUID_DASH: char = '-';
const GUID_LEN: usize = 36;
/// The last code Inno's installers end with on their own.
const INNO_LAST: u8 = 8;

/// Settings for `cargo xtask dist`, from `[workspace.metadata.dist]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DistConfig {
    /// Folder, under the workspace root, for what it makes.
    pub out_dir: String,
    /// A version's release tag, with `{version}`.
    pub tag: String,
    /// A release's file after the project's address, with `{tag}` and `{file}`.
    pub download: String,
    /// Folder, under the workspace root, of the agreement's drafts.
    pub agreement: String,
    /// The languages every package speaks, the first one its fallback.
    pub languages: Vec<String>,
    /// Where kx-ui's texts give the Settings window's title.
    pub titles: Titles,
    /// The Windows installer and portable folder.
    pub windows: Windows,
    /// The Linux package.
    pub linux: Linux,
    /// A release's gathered files, parts lists and notes.
    pub release: Release,
}

/// Where the Settings window's title lies in kx-ui's texts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Titles {
    /// Folder, under the workspace root, of `<language>.ftl`.
    pub dir: String,
    /// The message and its attribute.
    pub message: String,
    pub attribute: String,
    /// The term that stands for the app's name.
    pub term: String,
}

/// The Windows installer's settings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Windows {
    /// The installer's script, under the workspace root.
    pub script: String,
    /// The installer's and the zip's names, with `{product}` and `{version}`.
    pub installer: String,
    pub portable: String,
    /// The installer's own id, a GUID.
    pub app_id: String,
    /// The switch that gives full powers to an install without questions.
    pub full_powers: String,
    /// What an install that names another folder ends with.
    pub other_folder: u8,
    /// How often and how far apart the helper is tried again after "in use".
    pub helper: Helper,
    /// The mutex that keeps two installers apart.
    pub setup_mutex: String,
    /// The oldest Windows accepted, and the processors.
    pub oldest: String,
    pub arch: String,
    /// The made icon of Settings' Start-menu entry.
    pub settings_icon: String,
    /// The installer's pictures.
    pub wizard: Wizard,
    /// Where Windows names the person removing the app and their folders.
    pub person: Person,
    /// Where Windows lists installed programs, under HKLM.
    pub uninstall: Uninstall,
    /// The pages' sizes for one finger.
    pub pages: Pages,
    /// The start at sign-in's task, the `--quit` calls and the packing.
    pub signin_task: String,
    pub quit_calls: u32,
    pub compression: String,
    /// The message of each helper code, by the code's name.
    pub reasons: BTreeMap<String, String>,
    /// The recorder's table, under the workspace root.
    pub media: String,
    /// The folder of winget's listing table and texts, under the workspace root.
    pub winget: String,
    /// Inno Setup.
    pub inno: Inno,
}

impl DistConfig {
    /// The release tag of `version`.
    pub(crate) fn tag(&self, version: &str) -> String {
        self.tag.replace(VERSION, version)
    }

    /// Where `file` of the release `version` lies on the project's page `repository`.
    pub(crate) fn download(&self, repository: &str, version: &str, file: &str) -> String {
        let rest = self.download.replace(TAG, &self.tag(version));
        format!("{repository}/{}", rest.replace(FILE, file))
    }

    /// What the made agreements' names start with: the last of the drafts' folder.
    pub(crate) fn agreement_stem(&self) -> &str {
        self.agreement.rsplit(SEP).next().unwrap_or_default()
    }

    /// Rejects blank values, paths and names that are not plain, names without the version, a malformed id, no tries,
    /// and a language without Inno's messages.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let w = &self.windows;
        let rel = [
            ("out_dir", &self.out_dir),
            ("agreement", &self.agreement),
            ("titles.dir", &self.titles.dir),
            ("script", &w.script),
            ("media", &w.media),
            ("winget", &w.winget),
            ("inno.notice.from", &w.inno.notice.from),
        ];
        first_failing(&rel, is_relative_plain, ConfigError::NotRelative)?;
        self.check_texts()?;
        let names = [
            ("settings_icon", &w.settings_icon),
            ("wizard.icon", &w.wizard.icon),
            ("inno.compiler", &w.inno.compiler),
            ("inno.notice.name", &w.inno.notice.name),
            ("signin_task", &w.signin_task),
        ];
        first_failing(&names, is_plain_name, ConfigError::NotPlain)?;
        self.check_names()?;
        self.check_languages()?;
        let counts = [
            ("helper.tries", w.helper.tries),
            ("quit_calls", w.quit_calls),
        ];
        if let Some((n, _)) = counts.iter().find(|(_, c)| *c == 0) {
            return Err(ConfigError::ZeroValue(n));
        }
        if w.reasons.is_empty() || !w.reasons.values().all(|m| is_plain_name(m)) {
            return Err(ConfigError::NotPlain("reasons"));
        }
        if w.other_folder <= INNO_LAST {
            return Err(ConfigError::Lacks("other_folder", "a code Inno lacks"));
        }
        w.pages.check()?;
        w.wizard.check()?;
        self.release.check(&self.out_dir)?;
        self.linux.check()
    }

    /// No text the installer needs is blank.
    fn check_texts(&self) -> Result<(), ConfigError> {
        let w = &self.windows;
        let texts = [
            ("titles.message", &self.titles.message),
            ("titles.attribute", &self.titles.attribute),
            ("titles.term", &self.titles.term),
            ("full_powers", &w.full_powers),
            ("setup_mutex", &w.setup_mutex),
            ("oldest", &w.oldest),
            ("arch", &w.arch),
            ("person.sessions", &w.person.sessions),
            ("person.user", &w.person.user),
            ("person.profiles", &w.person.profiles),
            ("person.profile", &w.person.profile),
            ("person.local", &w.person.local),
            ("person.key", &w.person.key),
            ("person.data", &w.person.data),
            ("uninstall.key", &w.uninstall.key),
            ("uninstall.folder", &w.uninstall.folder),
            ("uninstall.version", &w.uninstall.version),
            ("compression", &w.compression),
            ("inno.version", &w.inno.version),
            ("inno.env", &w.inno.env),
            ("inno.spawned", &w.inno.spawned),
            ("inno.url", &w.inno.url),
            ("inno.sha256", &w.inno.sha256),
            ("inno.notice.part", &w.inno.notice.part),
            ("inno.notice.licence", &w.inno.notice.licence),
        ];
        first_failing(&texts, |v| !v.trim().is_empty(), ConfigError::EmptyValue)
    }

    /// Each name and the tag must hold the version, so two versions never share a file, and the id must be a GUID.
    fn check_names(&self) -> Result<(), ConfigError> {
        let w = &self.windows;
        let named = [
            ("tag", &self.tag),
            ("installer", &w.installer),
            ("portable", &w.portable),
        ];
        first_failing(
            &named,
            |v| v.contains(VERSION),
            |n| ConfigError::Lacks(n, VERSION),
        )?;
        if let Some(place) = [TAG, FILE].iter().find(|p| !self.download.contains(**p)) {
            return Err(ConfigError::Lacks("download", place));
        }
        if w.installer == w.portable {
            return Err(ConfigError::Same("installer", "portable"));
        }
        if !is_guid(&w.app_id) {
            return Err(ConfigError::Lacks("app_id", "a GUID without braces"));
        }
        Ok(())
    }

    /// Every language is a plain name, listed once, with Inno's messages.
    fn check_languages(&self) -> Result<(), ConfigError> {
        const LANGS: &str = "languages";
        if self.languages.is_empty() {
            return Err(ConfigError::EmptyList(LANGS));
        }
        let mut seen = self.languages.clone();
        seen.sort_unstable();
        seen.dedup();
        if seen.len() != self.languages.len() || !self.languages.iter().all(|l| is_plain_name(l)) {
            return Err(ConfigError::NotPlain(LANGS));
        }
        let messages = &self.windows.inno.messages;
        if !self.languages.iter().all(|l| messages.contains_key(l)) {
            return Err(ConfigError::NotListed(LANGS, "inno.messages"));
        }
        Ok(())
    }
}

/// True for a GUID's text: five groups of hex digits joined by dashes, 36 characters, without braces.
fn is_guid(id: &str) -> bool {
    let groups: Vec<usize> = id.split(GUID_DASH).map(str::len).collect();
    let hex = id.chars().all(|c| c == GUID_DASH || c.is_ascii_hexdigit());
    id.len() == GUID_LEN && hex && groups == [8, 4, 4, 4, 12]
}

mod install;
mod linux;
mod parts;
mod release;
#[cfg(test)]
pub(super) mod tests;
