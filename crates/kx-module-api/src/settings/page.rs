//! A settings owner's page file, `settings-page.toml` (ADR-0063): its rows by key, each with its kind, Settings section,
//! order, style and ties. Pure helpers step a row's value through an acceptor, the owner's own check, so ranges stay in
//! `settings.rs`.

mod check;
mod names;
mod raw;
mod shown;
mod walk;

/// The key of the kernel's switch in Features and system whose state the system's sign-in entry decides with it
/// (ADR-0110), so the UI shows that state rather than the value alone.
pub const SIGN_IN: &str = "sign_in";

pub use names::{Action, ChoiceSource, Ends, Section, Style, SubPage, Unit};
pub use shown::{Digits, Shown, milli};

use crate::SettingsError;
use serde::Deserialize;
use toml::Value;

/// One owner's page: its rows, in file order.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// The rows.
    pub rows: Vec<Row>,
}

/// One row of a Settings section.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "raw::RawRow")]
pub struct Row {
    /// The owner's setting it shows or edits, else the row's own id; it names the row's text. A list row and a row
    /// opening a sub-page that `edits_key` name their setting (Keyboard parts its switch); toggles, buttons and
    /// Features use an id.
    pub key: String,
    /// The Settings section it sits in.
    pub section: Section,
    /// Its place in that section, which may gather rows of several owners.
    pub order: u16,
    /// It sits on the section's Advanced page.
    pub advanced: bool,
    /// The sub-page it sits on in place of the section's own pages, one that `holds_rows`.
    pub sub: Option<SubPage>,
    /// The switch that makes it live; that switch's own `under` counts too.
    pub under: Option<String>,
    /// Another key of the owner whose limit a dimmed button explains.
    pub tie: Option<String>,
    /// How it draws its value: always one for a choice (chevrons by default), `Chord` or none for a switch, none for
    /// the other kinds.
    pub style: Option<Style>,
    /// How it shows and changes.
    pub control: Control,
    /// A listed choice's text ids, one per value in order, for values that are no word; empty when each names itself.
    pub names: Vec<String>,
    /// The setting a button puts back to its default.
    pub resets: Option<String>,
}

/// How a row shows its value and changes it.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// On or off.
    Switch,
    /// On or off over a setting of words, which may hold others: any word but `on` reads as off.
    Worded {
        /// The word a flip off writes.
        off: String,
        /// The word that reads as on.
        on: String,
    },
    /// A number with minus and plus.
    Number {
        /// How minus and plus move it.
        walk: Walk,
        /// How it reads.
        unit: Unit,
        /// 0 reads as Never.
        never: bool,
    },
    /// One of a few values; a value none matches reads as Custom.
    Choice(Choices),
    /// Chips to tick, kept in the order of `choices`.
    Chips {
        /// The chips' values.
        choices: Vec<Value>,
        /// How each chip reads; `None` when its value names its text.
        unit: Option<Unit>,
    },
    /// Several flags of the owner on one row, each an on/off chip named by its key.
    Toggles(Vec<String>),
    /// Opens a paged list.
    List(SubPage),
    /// Does one act.
    Button(Action),
    /// Opens a sub-page.
    Opens(SubPage),
    /// Only says something; it has no setting and no control.
    Text,
}

/// A choice row's values.
#[derive(Clone, Debug, PartialEq)]
pub enum Choices {
    /// Listed in the page.
    Listed(Vec<Value>),
    /// Filled in by the view from a source; the helpers treat the row as fixed until then.
    From(ChoiceSource),
}

/// How minus and plus move a number.
#[derive(Clone, Debug, PartialEq)]
pub enum Walk {
    /// Through these values, ascending.
    Steps(Vec<Value>),
    /// By this much.
    Step(Value),
    /// By the value of this key of the same section, as `size` steps by `size_step`.
    StepKey(String),
}

impl Page {
    /// Reads a page file.
    ///
    /// # Errors
    /// `SettingsError::Parse` for an unknown field, kind, section, act, sub-page, style or source, or a row its kind
    /// cannot use.
    pub fn parse(text: &str) -> Result<Self, SettingsError> {
        toml::from_str(text).map_err(|e: toml::de::Error| SettingsError::Parse(e.to_string()))
    }
}

#[cfg(test)]
mod tests;
