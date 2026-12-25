//! `cargo xtask dist <system>`: builds one system's packages from the checked stage. Windows gets the installer, made by
//! Inno Setup from `packaging/windows` with every name and value given here, and the portable folder's zip; winget gets
//! its listing's files, made from the built installer; Ubuntu, Debian and Mint get a `.deb`, and every other Linux the
//! one command with the folder it brings, both made on Linux.

mod app;
mod codes;
mod config;
mod deb;
mod facts;
mod fill;
mod iscc;
mod job;
mod licence;
mod linux;
mod portable;
mod release;
mod sbom;
mod script;
mod titles;
mod tree;
mod version;
mod windows;
mod winget;
mod zip;

use std::fmt::{self, Write as _};
use std::path::PathBuf;

use sha2::{Digest, Sha256};

pub(crate) use self::config::DistConfig;
#[cfg(test)]
pub(crate) use self::config::tests::shipped as shipped_config;
pub(crate) use self::linux::commands;
pub(crate) use self::release::{Download, downloads};
pub(crate) use self::script::agreements;
pub(crate) use self::version::unreleased;
pub(crate) use self::winget::id as winget_id;
use crate::cli::{DistTarget, ReleaseStep};
use crate::devtools::DevError;
use crate::workspace::{self, LoadError};

/// The section name under `workspace.metadata`.
const SECTION: &str = "dist";

/// Why a package was not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DistError {
    /// A tool, a file or the stage failed.
    Dev(DevError),
    /// The workspace's version cannot name a release.
    Version(String),
    /// The staged program was built at another version than the workspace's.
    Stamp {
        /// The workspace's version.
        want: String,
        /// The program's, if it tells one.
        got: Option<String>,
    },
    /// The installer's builder is another version than the table's.
    Tool {
        /// The table's version.
        want: String,
        /// What the builder printed.
        got: String,
    },
    /// A text the packages need did not read; it names which.
    Text(String),
    /// The built installer a listing is made from is not there; it names the file.
    Missing(String),
    /// The built installer carries another version than the workspace's.
    Installer {
        /// The workspace's version.
        want: String,
        /// The installer's, if it tells one.
        got: Option<String>,
    },
    /// winget's listing table, its texts or a field breaks winget's rules; it says how.
    Listing(String),
    /// A part of the `.deb` cannot be made; it says why.
    Deb(String),
    /// A part of the one command cannot be made; it says why.
    Command(String),
    /// The pushed tag does not name the workspace's version; it says why.
    Tag(String),
    /// A release's files, notes or newest version cannot be made; it says why.
    Release(String),
    /// The parts list cannot be made; it says why.
    Sbom(String),
    /// The package is built on another system, which it names.
    System(&'static str),
}

impl fmt::Display for DistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dev(e) => write!(f, "{e}"),
            Self::Version(why) => write!(f, "the version cannot name a release: {why}"),
            Self::Stamp { want, got } => {
                let got = got.as_deref().unwrap_or("none");
                write!(
                    f,
                    "the stage was built at version {got}, not {want}: run cargo xtask stage"
                )
            }
            Self::Tool { want, got } => {
                write!(f, "Inno Setup {want} is needed, this one says {got}")
            }
            Self::Text(what) => write!(f, "{what} did not read"),
            Self::Missing(file) => {
                write!(f, "{file} is missing: run cargo xtask dist windows first")
            }
            Self::Installer { want, got } => {
                let got = got.as_deref().unwrap_or("none");
                write!(
                    f,
                    "the installer was built at version {got}, not {want}: run cargo xtask dist windows"
                )
            }
            Self::Listing(why) => write!(f, "winget's listing: {why}"),
            Self::Deb(why) => write!(f, "the .deb: {why}"),
            Self::Command(why) => write!(f, "the one command: {why}"),
            Self::Tag(why) => write!(f, "the tag: {why}"),
            Self::Release(why) => write!(f, "the release: {why}"),
            Self::Sbom(why) => write!(f, "the parts list: {why}"),
            Self::System(name) => write!(f, "this package is built on {name} only"),
        }
    }
}

impl From<DevError> for DistError {
    fn from(err: DevError) -> Self {
        Self::Dev(err)
    }
}

impl From<LoadError> for DistError {
    fn from(err: LoadError) -> Self {
        Self::Dev(err.into())
    }
}

impl From<std::io::Error> for DistError {
    fn from(err: std::io::Error) -> Self {
        Self::Dev(err.into())
    }
}

/// Loads and validates the packages' settings from `cargo metadata` JSON.
pub(crate) fn load(json: &str) -> Result<DistConfig, LoadError> {
    let (_, config): (PathBuf, DistConfig) = workspace::root_and_section(json, SECTION)?;
    config.validate().map_err(workspace::config_error)?;
    Ok(config)
}

/// Builds the packages of `target`.
pub(crate) fn run(target: DistTarget) -> Result<(), DistError> {
    match target {
        DistTarget::Windows => windows::run(),
        DistTarget::Winget => winget::run(),
        DistTarget::Deb => deb::run(),
        DistTarget::Linux => linux::run(),
    }
}

/// Does one `step` of a release.
pub(crate) fn release(step: &ReleaseStep) -> Result<(), DistError> {
    release::run(step)
}

/// Lists every part of what this system's stage ships.
pub(crate) fn sbom() -> Result<(), DistError> {
    sbom::run()
}

/// The SHA-256 of `bytes` in lowercase hex.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        // Writing to a String cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_is_lowercase_hex() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
