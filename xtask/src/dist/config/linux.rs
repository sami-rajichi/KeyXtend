//! The Linux package's settings (`[workspace.metadata.dist.linux]`, ADR-0112) and their checks.

use serde::Deserialize;

use super::{Install, VERSION};
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths::{SEP, is_plain_name, is_relative_plain};

/// What parts a name in software centres into the names of a web address, the widest first.
const DOT: char = '.';
/// What stands for the processors in the package's file name.
pub(super) const ARCH: &str = "{arch}";

/// The `.deb`'s settings; each folder is a path from the system's root.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Linux {
    /// The package's file name, with `{product}`, `{version}` and `{arch}`, and its processors in Debian's words.
    pub deb: String,
    pub arch: String,
    /// The maker's address.
    pub mail: String,
    /// The stage's folder, the command's, and the one desktops' files go under.
    pub root: String,
    pub command: String,
    pub share: String,
    /// The folder, in `root`, of the start at sign-in's file.
    pub autostart: String,
    /// The folders of the licence note and of the software centres' file.
    pub notes: String,
    pub centre: String,
    /// The library whose packages carry the base's version.
    pub oldest: Oldest,
    /// The file a running udev keeps, by its whole path.
    pub udev: String,
    /// The maker's name in software centres.
    pub developer: String,
    /// The software centres' texts and file, and the folder of the control files, under the workspace root.
    pub texts: String,
    pub metainfo: String,
    pub control: String,
    /// The one terminal command.
    pub install: Install,
}

/// A library of the stage's table, and the version family of its base that its packages must reach.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Oldest {
    pub lib: String,
    pub family: String,
}

impl Linux {
    /// The file name `named` with the processors in it.
    pub(crate) fn name(&self, named: &str) -> String {
        named.replace(ARCH, &self.arch)
    }

    /// The name of `product` in software centres: its maker's, then its own.
    pub(crate) fn id(&self, product: &str) -> String {
        format!("{}{DOT}{product}", self.developer)
    }

    /// Rejects a folder or file off its root, a value that would break a control field, a file name without the
    /// version, and a name without its address.
    pub(super) fn check(&self) -> Result<(), ConfigError> {
        let rel = [
            ("linux.root", &self.root),
            ("linux.command", &self.command),
            ("linux.share", &self.share),
            ("linux.autostart", &self.autostart),
            ("linux.notes", &self.notes),
            ("linux.centre", &self.centre),
            ("linux.texts", &self.texts),
            ("linux.metainfo", &self.metainfo),
            ("linux.control", &self.control),
        ];
        first_failing(&rel, is_relative_plain, ConfigError::NotRelative)?;
        let names = [
            ("linux.deb", &self.deb),
            ("linux.arch", &self.arch),
            ("linux.developer", &self.developer),
            ("linux.oldest.lib", &self.oldest.lib),
            ("linux.oldest.family", &self.oldest.family),
        ];
        let word = |v: &str| is_plain_name(v) && !v.contains(char::is_whitespace);
        first_failing(&names, word, ConfigError::NotPlain)?;
        let udev = [("linux.udev", &self.udev)];
        let whole = |v: &str| v.strip_prefix(SEP).is_some_and(is_relative_plain);
        first_failing(&udev, whole, |n| ConfigError::Lacks(n, "a whole path"))?;
        let mail = [("linux.mail", &self.mail)];
        first_failing(&mail, is_mail, |n| ConfigError::Lacks(n, "one address"))?;
        if !self.deb.contains(VERSION) {
            return Err(ConfigError::Lacks("linux.deb", VERSION));
        }
        let address = [("linux.developer", &self.developer)];
        let dotted = |n| ConfigError::Lacks(n, "a web address's parts");
        first_failing(&address, |v| v.contains(DOT), dotted)?;
        self.install.check()
    }
}

/// True for one address: a name and a host of plain letters, digits and marks, so it cannot end its control field.
fn is_mail(text: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "+-._".contains(c);
    text.split_once('@').is_some_and(|(name, host)| {
        [name, host]
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(plain))
    })
}
