//! What the filmed copy's own lists hold for a picture, all made up: copies, saved entries and places for a backup.

use super::pose::texts;
use kx_module_api::ports::PlaceKind;
use toml::Value;

/// A place's kind by the picture tool's name for it.
const KINDS: [(&str, PlaceKind); 2] = [
    ("stick", PlaceKind::Removable),
    ("folder", PlaceKind::Folder),
];

/// A login: its name, its user and its password.
pub type Login = [String; 3];
/// A person: their entry's name, then the first field's value.
pub type Person = [String; 2];

/// What the lists hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Made {
    /// The copies, the newest first; an empty one is a picture.
    pub copies: Vec<String>,
    /// How many of the first ones are pinned.
    pub pinned: usize,
    /// The saved logins.
    pub logins: Vec<Login>,
    /// The saved people.
    pub people: Vec<Person>,
    /// Where a backup may live, by kind and name.
    pub places: Vec<(PlaceKind, String)>,
    /// Each of them holds a backup written now.
    pub backed: bool,
}

/// The lists of `N` texts in `value`.
fn sets<const N: usize>(value: &Value) -> Option<Vec<[String; N]>> {
    let each = value.as_array()?.iter();
    each.map(|v| texts(v)?.try_into().ok()).collect()
}

/// The place that `[kind, name]` tells.
fn place([kind, name]: [String; 2]) -> Option<(PlaceKind, String)> {
    let (_, kind) = KINDS.iter().find(|(id, _)| *id == kind)?;
    Some((*kind, name))
}

impl Made {
    /// Takes `value` for `key`; none when the key is not one of these or its value does not read.
    pub fn take(&mut self, key: &str, value: &Value) -> Option<()> {
        match key {
            "copies" => self.copies = texts(value)?,
            "pinned" => self.pinned = value.as_integer()?.try_into().ok()?,
            "logins" => self.logins = sets(value)?,
            "people" => self.people = sets(value)?,
            "places" => {
                let all = sets(value)?.into_iter();
                self.places = all.map(place).collect::<Option<_>>()?;
            }
            "backed" => self.backed = value.as_bool()?,
            _ => return None,
        }
        Some(())
    }

    /// Both have the same copies.
    pub fn same_copies(&self, other: &Self) -> bool {
        (&self.copies, self.pinned) == (&other.copies, other.pinned)
    }

    /// Both have the same entries and places.
    pub fn same_notes(&self, other: &Self) -> bool {
        let of = |m: &Self| {
            (
                m.logins.clone(),
                m.people.clone(),
                m.places.clone(),
                m.backed,
            )
        };
        of(self) == of(other)
    }
}
