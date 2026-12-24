//! Tidy and DCO config, deserialized from `[workspace.metadata]` in `Cargo.toml`, and the shared config errors.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::devtools::paths::{is_plain_name, is_relative_plain};

/// What starts a file's extension; an extension setting names it without the dot.
const EXT_DOT: char = '.';

/// Tidy check settings from `[workspace.metadata.tidy]`.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TidyConfig {
    /// A source file over this many lines fails tidy.
    pub max_file_lines: usize,
    /// A source file over this many lines warns.
    pub warn_file_lines: usize,
    /// File extensions the size rule scans.
    pub extensions: Vec<String>,
    /// Directories tidy scans for source files.
    pub scan_dirs: Vec<String>,
    /// Directories tidy never scans.
    pub skip_dirs: Vec<String>,
    /// Packages whose manifest is under this folder are apps, not modules.
    pub app_dir: String,
    /// Packages whose manifest is under this folder are test tools, which never ship.
    pub tool_dir: String,
    /// The build tool, which never ships; like the test tools, it may depend on a module, but not on a platform adapter.
    pub build_tool: String,
    /// Crate-name prefix for feature modules.
    pub module_prefix: String,
    /// Crate-name prefix for platform adapters.
    pub platform_prefix: String,
    /// Platform crates other platform adapters may depend on.
    pub platform_shared: Vec<String>,
    /// The only workspace crates a module may depend on.
    pub module_allowed: Vec<String>,
    /// The uiAccess app that the network and media bans protect.
    pub app: String,
    /// Network crates banned from the app.
    pub banned_network: Vec<String>,
    /// Media-decoding crates banned from the app.
    pub banned_media: Vec<String>,
    /// Crate features no package may turn on, listed by crate name.
    pub banned_features: BTreeMap<String, Vec<String>>,
    /// Crate features only builds, tests and tools may turn on, listed by crate name; the app's tree never does.
    pub build_only_features: BTreeMap<String, Vec<String>>,
    /// Attribute every non-platform crate root must carry.
    pub unsafe_attr: String,
    /// Attribute a test tool's or the bridge crate's roots may carry instead of `unsafe_attr`.
    pub deny_attr: String,
    /// Target kinds counted as a crate root for the unsafe-attribute rule.
    pub root_kinds: Vec<String>,
    /// Crates only tests and tools may depend on.
    pub test_only: Vec<String>,
    /// The one crate beside the platform adapters that holds `unsafe`: the cxx-qt bridges.
    pub bridge_crate: String,
    /// The folder, relative to that crate, that alone may hold `unsafe`.
    pub bridge_dir: String,
    /// The comment that must stand above each `unsafe` in the bridge folder.
    pub safety_tag: String,
    /// Folders whose packages' product code starts no process itself (tidy F4).
    pub spawn_dirs: Vec<String>,
    /// File extensions F4 reads.
    pub spawn_extensions: Vec<String>,
    /// Process-start APIs F4 bans, as paths: it looks for the last name in a file that also names the one before it,
    /// and for a rename or glob import of the one before it.
    pub banned_spawns: Vec<String>,
    /// Build scripts, as paths inside their package, which may start processes.
    pub build_scripts: Vec<String>,
    /// Product files, as paths from the workspace root, that may each start one system program themselves, as the
    /// manifest gives each one's reason (tidy F4).
    #[serde(default)]
    pub spawn_allowed: Vec<String>,
    /// Modules whose files must not name some crates (tidy F5), as the worker's two jobs stay apart.
    pub apart: Vec<Apart>,
    /// The folder name that holds user texts, wherever it sits (tidy F6).
    pub text_dir: String,
    /// The file extension of a user-text file.
    pub text_ext: String,
    /// System names a user text may say only under a key with that system's suffix (tidy F6, ADR-0065).
    pub host_words: Vec<HostWord>,
    /// Folders of the app's QML (tidy F7).
    pub qml_dirs: Vec<String>,
    /// File extensions F7 reads.
    pub qml_extensions: Vec<String>,
    /// Calls F7 bans there, as each lists an object's names or values.
    pub name_walks: Vec<String>,
}

/// A system's name and the key suffix of the per-host texts that alone may say it (tidy F6).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HostWord {
    /// The name, matched as a whole word with its case.
    pub word: String,
    /// The end of a key that may say it, such as `-windows`.
    pub suffix: String,
}

/// One module of a package whose files must not name the `banned` crates (tidy F5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Apart {
    /// The package.
    pub package: String,
    /// The module's folder inside the package, `/`-separated; its `.rs` file beside it counts too.
    pub module: String,
    /// The crates its files must not name, as packages are named.
    pub banned: Vec<String>,
}

impl TidyConfig {
    /// Rejects a config whose limits or lists don't make sense.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        if self.warn_file_lines > self.max_file_lines {
            return Err(ConfigError::WarnExceedsMax);
        }
        self.check_lists()?;
        self.check_maps()?;
        let texts = [
            ("tool_dir", &self.tool_dir),
            ("build_tool", &self.build_tool),
            ("deny_attr", &self.deny_attr),
            ("bridge_crate", &self.bridge_crate),
            ("bridge_dir", &self.bridge_dir),
            ("safety_tag", &self.safety_tag),
            ("text_dir", &self.text_dir),
            ("text_ext", &self.text_ext),
        ];
        if let Some((name, _)) = texts.iter().find(|(_, v)| v.trim().is_empty()) {
            return Err(ConfigError::EmptyValue(name));
        }
        if !is_plain_name(&self.text_dir) {
            return Err(ConfigError::NotPlain("text_dir"));
        }
        if !is_plain_name(&self.text_ext) || self.text_ext.contains(EXT_DOT) {
            return Err(ConfigError::NotPlain("text_ext"));
        }
        Ok(())
    }

    /// Rejects an empty required list, a blank entry in any list or host word, and a path outside its place.
    fn check_lists(&self) -> Result<(), ConfigError> {
        // An empty list, or a blank entry, would make its check pass while reading nothing.
        let required = [
            ("extensions", &self.extensions),
            ("scan_dirs", &self.scan_dirs),
            ("spawn_dirs", &self.spawn_dirs),
            ("spawn_extensions", &self.spawn_extensions),
            ("banned_spawns", &self.banned_spawns),
            ("qml_dirs", &self.qml_dirs),
            ("qml_extensions", &self.qml_extensions),
            ("name_walks", &self.name_walks),
        ];
        if let Some((name, _)) = required.iter().find(|(_, l)| l.is_empty()) {
            return Err(ConfigError::EmptyList(name));
        }
        let others = [
            ("skip_dirs", &self.skip_dirs),
            ("module_allowed", &self.module_allowed),
            ("banned_network", &self.banned_network),
            ("banned_media", &self.banned_media),
            ("root_kinds", &self.root_kinds),
            ("test_only", &self.test_only),
            ("build_scripts", &self.build_scripts),
            ("spawn_allowed", &self.spawn_allowed),
        ];
        let blank = |l: &Vec<String>| l.iter().any(|v| v.trim().is_empty());
        if let Some((name, _)) = required.iter().chain(&others).find(|(_, l)| blank(l)) {
            return Err(ConfigError::BlankEntry(name));
        }
        self.check_paths()?;
        self.apart.iter().try_for_each(Apart::validate)?;
        if self.host_words.is_empty() {
            return Err(ConfigError::EmptyList("host_words"));
        }
        let blank = |h: &HostWord| h.word.trim().is_empty() || h.suffix.trim().is_empty();
        if self.host_words.iter().any(blank) {
            return Err(ConfigError::BlankEntry("host_words"));
        }
        Ok(())
    }

    /// Rejects a build script outside its package, and a file allowed to spawn or a QML folder outside the workspace.
    fn check_paths(&self) -> Result<(), ConfigError> {
        let paths = [
            ("build_scripts", &self.build_scripts),
            ("spawn_allowed", &self.spawn_allowed),
            ("qml_dirs", &self.qml_dirs),
        ];
        let outside = |l: &&Vec<String>| !l.iter().all(|s| is_relative_plain(s));
        match paths.iter().find(|(_, l)| outside(l)) {
            Some((name, _)) => Err(ConfigError::NotRelative(name)),
            None => Ok(()),
        }
    }

    /// Rejects a blank crate name, a crate with no feature, or a blank feature in a feature map, which would ban
    /// nothing.
    fn check_maps(&self) -> Result<(), ConfigError> {
        let maps = [
            ("banned_features", &self.banned_features),
            ("build_only_features", &self.build_only_features),
        ];
        let blank = |(name, features): (&String, &Vec<String>)| {
            let none = features.is_empty() || features.iter().any(|f| f.trim().is_empty());
            name.trim().is_empty() || none
        };
        match maps.iter().find(|(_, m)| m.iter().any(blank)) {
            Some((name, _)) => Err(ConfigError::BlankEntry(name)),
            None => Ok(()),
        }
    }
}

impl Apart {
    /// Rejects a blank package or crate, no crate, and a module outside its package, which would read nothing.
    fn validate(&self) -> Result<(), ConfigError> {
        const NAME: &str = "apart";
        let blank = |v: &String| v.trim().is_empty();
        if blank(&self.package) || self.banned.iter().any(blank) {
            return Err(ConfigError::BlankEntry(NAME));
        }
        if self.banned.is_empty() {
            return Err(ConfigError::EmptyList(NAME));
        }
        if !is_relative_plain(&self.module) {
            return Err(ConfigError::NotRelative(NAME));
        }
        Ok(())
    }
}

/// DCO check settings from `[workspace.metadata.dco]`.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DcoConfig {
    /// Commit trailer that counts as a sign-off.
    pub trailer: String,
    /// Authors exempt from the DCO check.
    pub exempt_authors: Vec<String>,
}

/// A `workspace.metadata` value that fails validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfigError {
    /// `warn_file_lines` is greater than `max_file_lines`.
    WarnExceedsMax,
    /// A required list is empty.
    EmptyList(&'static str),
    /// A required text value is empty or blank.
    EmptyValue(&'static str),
    /// A count that must be non-zero is zero.
    ZeroValue(&'static str),
    /// An exit code is below 1.
    NotPositive(&'static str),
    /// A text holds a `"` or ends with `\`, which breaks command-line quoting.
    NotQuotable(&'static str),
    /// The first value must be smaller than the second.
    NotBelow(&'static str, &'static str),
    /// Two values that must differ are equal.
    Same(&'static str, &'static str),
    /// A value must be one plain file or folder name.
    NotPlain(&'static str),
    /// A value must be a relative `/`-separated path of plain names.
    NotRelative(&'static str),
    /// The first value must name only entries of the second list.
    NotListed(&'static str, &'static str),
    /// A list must hold only files with the given extension.
    NotType(&'static str, &'static str),
    /// A list holds an empty or blank entry.
    BlankEntry(&'static str),
    /// A value lacks what it must hold, which the second names.
    Lacks(&'static str, &'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WarnExceedsMax => write!(f, "warn_file_lines exceeds max_file_lines"),
            Self::EmptyList(name) | Self::EmptyValue(name) => write!(f, "{name} must not be empty"),
            Self::ZeroValue(name) => write!(f, "{name} must not be zero"),
            Self::NotPositive(name) => write!(f, "{name} must be at least 1"),
            Self::NotQuotable(name) => write!(f, "{name} must not contain \" or end with \\"),
            Self::NotBelow(name, limit) => write!(f, "{name} must be smaller than {limit}"),
            Self::Same(a, b) => write!(f, "{a} and {b} must differ"),
            Self::NotPlain(name) => write!(f, "{name} must be one plain name"),
            Self::NotRelative(name) => write!(f, "{name} must be a relative path of plain names"),
            Self::NotListed(name, list) => write!(f, "{name} must name only entries of {list}"),
            Self::NotType(name, ext) => write!(f, "{name} must hold only .{ext} files"),
            Self::BlankEntry(name) => write!(f, "{name} must hold no blank entry"),
            Self::Lacks(name, what) => write!(f, "{name} must hold {what}"),
        }
    }
}

#[cfg(test)]
mod tests;
