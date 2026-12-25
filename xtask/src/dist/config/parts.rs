//! The dist table's smaller parts: the helper's tries, the pictures, the person's and the programs' keys, the pages'
//! sizes and Inno Setup, with the checks of the first ones.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::config::ConfigError;

/// The wizard sizes Inno takes, in percent.
const INNO_SIZES: std::ops::RangeInclusive<u16> = 100..=150;

/// The helper's tries after "in use".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Helper {
    pub tries: u32,
    pub wait_ms: u32,
}

/// The installer's pictures, from the made icon `icon`: the small ones' sizes, the side one's, and its canvas.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wizard {
    pub icon: String,
    pub small: Vec<u16>,
    pub side: u16,
    pub canvas: [u16; 2],
}

/// Windows' session record and its value naming the person, the PC's profiles and the value naming each one's folder,
/// the data folder under it, and the person's own key and value naming that folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Person {
    pub sessions: String,
    pub user: String,
    pub profiles: String,
    pub profile: String,
    pub local: String,
    pub key: String,
    pub data: String,
}

/// The installed programs' key and the values naming an install's folder and version.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Uninstall {
    pub key: String,
    pub folder: String,
    pub version: String,
}

/// The wizard's size in percent, the buttons' least width and height, and a row's height, at 100 %.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pages {
    pub size: u16,
    pub button: [u16; 2],
    pub row: u16,
}

/// Inno Setup's version, the switch of its own elevated copy, where it lies, and its messages for each language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Inno {
    pub version: String,
    pub spawned: String,
    pub env: String,
    pub compiler: String,
    pub url: String,
    pub sha256: String,
    pub notice: Notice,
    pub messages: BTreeMap<String, String>,
}

/// What the installer adds and puts among the notices: the part and its licence in words, and the licence's file under
/// the workspace root and its name there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Notice {
    pub part: String,
    pub licence: String,
    pub from: String,
    pub name: String,
}

impl Pages {
    /// A size Inno takes, and buttons and rows of some size.
    pub(super) fn check(self) -> Result<(), ConfigError> {
        if !INNO_SIZES.contains(&self.size) {
            return Err(ConfigError::Lacks("pages.size", "a size Inno takes"));
        }
        if self.row == 0 || self.button.contains(&0) {
            return Err(ConfigError::ZeroValue("pages"));
        }
        Ok(())
    }
}

impl Wizard {
    /// Some small picture, and a canvas that holds the side one.
    pub(super) fn check(&self) -> Result<(), ConfigError> {
        if self.small.is_empty() {
            return Err(ConfigError::EmptyList("wizard.small"));
        }
        if self.canvas.iter().any(|&c| c < self.side) {
            return Err(ConfigError::Lacks(
                "wizard.canvas",
                "room for the side picture",
            ));
        }
        Ok(())
    }
}
