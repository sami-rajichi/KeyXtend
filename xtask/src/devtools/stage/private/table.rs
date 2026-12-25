//! The `[private]` settings: where the building PC's folders and names are found, how shipped texts name them, and
//! the C++ compiler's flag that writes a folder as its word.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::super::config::each;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths;

/// What a C++ flag's text holds where the folder and its word go.
pub(super) const FROM: &str = "{from}";
pub(super) const TO: &str = "{to}";

/// Where the building PC's folders and names are found and how shipped texts name them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PrivateConfig {
    /// The folder, under cargo's target folder, of the builds that ship.
    pub build_dir: String,
    /// The env vars naming the building person's home folder; at least one must be set.
    pub home: Vec<String>,
    /// The env vars naming their user name.
    pub user: Vec<String>,
    /// The env vars naming the PC.
    pub pc: Vec<String>,
    /// A file that holds the PC's name where no variable does.
    #[serde(default)]
    pub pc_file: Option<String>,
    /// The env var naming each tool's folder, by the word that replaces it.
    pub tools: BTreeMap<String, String>,
    /// The words for the folders and names found another way.
    pub words: Words,
    /// The C++ compiler's flag that replaces a folder, by system.
    pub cpp: BTreeMap<String, CppFlag>,
    /// The command that prints the short name of the folder it runs in, by system; only Windows keeps such names.
    #[serde(default)]
    pub short: BTreeMap<String, Vec<String>>,
}

/// The words for the home, Qt, workspace and target folders, the user name and the PC's name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    /// The person's home folder.
    pub home: String,
    /// Qt's folder.
    pub qt: String,
    /// The workspace.
    pub root: String,
    /// Cargo's target folder.
    pub target: String,
    /// The person's user name.
    pub user: String,
    /// The PC's name.
    pub pc: String,
}

/// A C++ compiler's flag that replaces the folder `{from}` by `{to}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CppFlag {
    /// The flag's text.
    pub flag: String,
    /// True where the first of several matching flags counts, false where the last does.
    pub first: bool,
    /// The env vars the flags go in, after what each already holds.
    pub vars: Vec<String>,
    /// True where the compiler reads quotes in those, so a folder with a space keeps its flag.
    pub spaces: bool,
}

impl PrivateConfig {
    /// Rejects a build folder or word that is not plain, unnamed variables, and a flag or command without its parts.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let filled = |v: &str| !v.trim().is_empty();
        let dir = [("build_dir", &self.build_dir)];
        first_failing(&dir, paths::is_plain_name, ConfigError::NotPlain)?;
        for (name, list) in [("home", &self.home), ("user", &self.user), ("pc", &self.pc)] {
            each(name, list, filled, ConfigError::EmptyValue)?;
        }
        let Words {
            home,
            qt,
            root,
            target,
            user,
            pc,
        } = &self.words;
        let words = [home, qt, root, target, user, pc].map(|w| ("words", w));
        first_failing(&words, paths::is_plain_name, ConfigError::NotPlain)?;
        let words: Vec<_> = self.tools.keys().map(|w| ("tools", w)).collect();
        first_failing(&words, paths::is_plain_name, ConfigError::NotPlain)?;
        let vars: Vec<_> = self.tools.values().map(|v| ("tools", v)).collect();
        first_failing(&vars, filled, ConfigError::EmptyValue)?;
        self.validate_commands()
    }

    /// Rejects a C++ flag without its folder or variable, and an empty short-name command.
    fn validate_commands(&self) -> Result<(), ConfigError> {
        let filled = |v: &str| !v.trim().is_empty();
        let flags: Vec<_> = self.cpp.values().map(|c| ("cpp", &c.flag)).collect();
        first_failing(&flags, |f| f.contains(FROM), ConfigError::EmptyValue)?;
        for cpp in self.cpp.values() {
            each("vars", &cpp.vars, filled, ConfigError::EmptyValue)?;
        }
        let mut commands = self.short.values();
        commands.try_for_each(|c| each("short", c, filled, ConfigError::EmptyValue))
    }
}
