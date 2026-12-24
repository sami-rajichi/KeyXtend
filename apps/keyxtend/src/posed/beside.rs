//! What a pose has come up beside the keyboard: one of the app's own notices on its banner, and the tray icon's menu in
//! the language of the picture.

use super::pose::sides;
use kx_module_api::ports::Point;
use toml::Value;

/// The notices, by the picture tool's names for them.
const NOTES: [(&str, Note); 3] = [
    ("news", Note::News),
    ("simple", Note::Simple),
    ("stopped", Note::Stopped),
];

/// One of the app's own notices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The question whether to look for new versions.
    News,
    /// What a copy lacks that was installed the simple way.
    Simple,
    /// The scroll pad stopped after an error.
    Stopped,
}

/// What comes up.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Beside {
    /// The banner's notice.
    pub note: Option<Note>,
    /// The tray icon's menu is open, as after a click at this point of the screen.
    pub menu: Option<Point>,
    /// The display language that this menu speaks; the system's own without one.
    pub speaks: Option<String>,
}

/// The notice that `value` names.
fn note(value: &Value) -> Option<Note> {
    let name = value.as_str()?;
    let known = NOTES.iter().find(|(own, _)| *own == name);
    known.map(|(_, note)| *note)
}

/// The point `[x, y]` in `value`.
fn point(value: &Value) -> Option<Point> {
    let [x, y] = sides(value)?.try_into().ok()?;
    Some(Point { x, y })
}

impl Beside {
    /// Takes `value` for `key`; none when the key is not one of these or its value does not read.
    pub fn take(&mut self, key: &str, value: &Value) -> Option<()> {
        match key {
            "note" => self.note = Some(note(value)?),
            "menu" => self.menu = Some(point(value)?),
            "speaks" => self.speaks = Some(value.as_str()?.into()),
            _ => return None,
        }
        Some(())
    }
}
