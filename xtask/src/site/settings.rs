//! A setting's default, by its section and key: its value from the owner's `defaults.toml`, its unit from the owner's
//! `settings-page.toml`, and the words the Settings window says it in from the app's own texts.

use std::path::{Path, PathBuf};

use kx_module_api::page::{Control, Page, Unit, milli};
use toml::{Table, Value};

use super::ftl::fill::Fact;
use super::texts::Texts;
use crate::devtools::paths::join_rel;

/// What stands for a section in the pattern of an owner's folder, and what parts a section from its key.
pub(super) const OWNER: &str = "{owner}";
const JOIN: char = '-';
/// An owner's files.
const DEFAULTS: &str = "defaults.toml";
const PAGE: &str = "settings-page.toml";
/// The app's texts: the units, a switch's words, a 0 that means never, and the numbers' marks.
const UNITS: &str = "set-unit";
const ON: &str = "set-control.on";
const OFF: &str = "set-control.off";
const NEVER: &str = "set-control.never";
const DECIMAL: &str = "num.decimal";
const GROUP: &str = "num.group";
/// The space a line never ends at.
const NO_BREAK: &str = "\u{a0}";
/// The facts a unit's text takes.
const COUNT: &str = "count";
const FORM: &str = "form";

/// The settings' owners.
#[derive(Debug)]
pub(super) struct Settings {
    pub root: PathBuf,
    /// The patterns of an owner's folder under `root`.
    pub owners: Vec<String>,
}

impl Settings {
    /// The settings of the workspace `root`, whose owners' folders fit one of the patterns `owners`.
    pub(super) fn new(root: &Path, owners: &[String]) -> Self {
        Self {
            root: root.to_path_buf(),
            owners: owners.to_vec(),
        }
    }

    /// The folder of the owner of the section `name`.
    fn owner(&self, name: &str) -> Option<PathBuf> {
        let folder = |p: &String| join_rel(self.root.clone(), &p.replace(OWNER, name));
        let mut folders = self.owners.iter().map(folder);
        folders.find(|f| f.join(DEFAULTS).is_file())
    }

    /// The default of `setting`, a section and a key as `mouse-hold_ms`, and its row in Settings, if it has one.
    fn find(&self, setting: &str) -> Result<(Value, Option<Control>), String> {
        let unknown = || format!("no setting is named {setting}");
        let (section, key) = setting.split_once(JOIN).ok_or_else(unknown)?;
        let folder = self.owner(section).ok_or_else(unknown)?;
        let read = |file: &str| std::fs::read_to_string(folder.join(file));
        let broken = |file: &str, e: String| format!("{file} of {section} did not read: {e}");
        let body = read(DEFAULTS).map_err(|e| broken(DEFAULTS, e.to_string()))?;
        let table: Table = body
            .parse()
            .map_err(|e: toml::de::Error| broken(DEFAULTS, e.to_string()))?;
        let value = table.get(key).cloned().ok_or_else(unknown)?;
        // An owner without a page has no rows.
        let page = read(PAGE).unwrap_or_default();
        if page.is_empty() {
            return Ok((value, None));
        }
        let page = Page::parse(&page).map_err(|e| broken(PAGE, e.to_string()))?;
        let row = page.rows.into_iter().find(|r| r.key == key);
        Ok((value, row.map(|r| r.control)))
    }

    /// The default of `setting` as data.
    pub(super) fn raw(&self, setting: &str) -> Result<serde_json::Value, String> {
        let (value, _) = self.find(setting)?;
        serde_json::to_value(value).map_err(|e| e.to_string())
    }

    /// The default of `setting` as Settings says it with the app's `words`: a number in its unit, or a switch's word. A
    /// list is said as how many things it holds.
    pub(super) fn say(&self, words: &Texts, setting: &str) -> Result<String, String> {
        let (value, control) = self.find(setting)?;
        match (value, control) {
            (Value::Boolean(on), Some(Control::Switch)) => plain(words, if on { ON } else { OFF }),
            (value, Some(Control::Number { unit, never, .. })) => {
                number(words, &value, unit, never)
            }
            (Value::Array(list), _) => {
                number(words, &Value::from(things(&list)), Unit::Count, false)
            }
            _ => Err(format!(
                "{setting} is no list, and no number or switch in Settings, so it has no words"
            )),
        }
    }
}

/// How many things `list` and the lists in it hold.
fn things(list: &[Value]) -> i64 {
    let each = |v: &Value| v.as_array().map_or(1, |inner| things(inner));
    list.iter().map(each).sum()
}

/// The app's text `id`, which takes no fact.
fn plain(words: &Texts, id: &str) -> Result<String, String> {
    words.words(id, &|fact| Err(format!("{id} needs {fact}")))
}

/// `value` in `unit`, which stay on one line, where 0 is said as never if `never`.
fn number(words: &Texts, value: &Value, unit: Unit, never: bool) -> Result<String, String> {
    let milli = milli(value).ok_or_else(|| format!("{value} is no number from 0"))?;
    if never && milli == 0 {
        return plain(words, NEVER);
    }
    let shown = unit.shown(milli);
    let digits = shown
        .digits
        .text(&plain(words, DECIMAL)?, &plain(words, GROUP)?);
    let Some(name) = shown.unit else {
        return Ok(digits);
    };
    let fact = |fact: &str| match fact {
        COUNT => Ok(Fact::Words(digits.clone())),
        FORM => Ok(Fact::Number(shown.plural)),
        _ => Err(format!("{UNITS} needs {fact}")),
    };
    let said = words.words(&format!("{UNITS}.{name}"), &fact)?;
    Ok(said.replace(' ', NO_BREAK))
}

#[cfg(test)]
mod tests;
