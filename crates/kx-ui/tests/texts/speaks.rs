//! The face the fixtures' hubs read: it shows a layout in one language beside a Turkish one, and lists a few shortcuts,
//! named and drawn as the keyboard's layer does, so Arrange shortcuts fills more than one page.

use kx_module_api::ports::{
    FaceAction, FaceError, FaceReply, FaceShortcut, KeyboardFace, ShortcutId,
};
use serde_json::Value;

/// The shortcuts it lists, in the keyboard's order: more than one page of tiles.
const SHORTCUTS: [&str; 14] = [
    "copy",
    "paste",
    "cut",
    "select-all",
    "undo",
    "redo",
    "copy-all",
    "find",
    "save",
    "print",
    "emoji",
    "new-tab",
    "refresh",
    "zoom-in",
];

/// The second layout's language: not one of the app's, so Translate into tags a language past them.
const OTHER: &str = "tr";

/// A face that shows a layout in language `0`; the fixtures read only its languages and its shortcuts.
pub struct Speaks(pub String);

impl KeyboardFace for Speaks {
    fn board_json(&self) -> String {
        Value::Null.to_string()
    }

    fn state_json(&self, _: usize) -> String {
        Value::Null.to_string()
    }

    fn lang(&self) -> String {
        self.0.clone()
    }

    fn langs(&self) -> Vec<String> {
        vec![self.0.clone(), OTHER.to_owned()]
    }

    fn row_px(&self) -> f64 {
        f64::from(crate::board::row())
    }

    fn shortcuts(&self) -> Vec<FaceShortcut> {
        let listed = |id: &&str| FaceShortcut {
            id: ShortcutId::new(id).expect("a shortcut id"),
            name: format!("shortcut.{id}"),
            icon: format!("shortcuts.{id}"),
        };
        SHORTCUTS.iter().map(listed).collect()
    }

    fn act(&self, _: FaceAction) -> Result<FaceReply, FaceError> {
        Ok(FaceReply::default())
    }
}
