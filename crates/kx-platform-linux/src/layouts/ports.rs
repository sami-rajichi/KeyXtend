//! What the layout source reads through (P15): the desktop's list and pick, the X server's keyboard, and Wayland's EIS
//! keyboard. Linux gives the real ones and tests give fakes, so the source's routing is tested everywhere.

use super::Table;
use crate::keymap::{Keymap, Rmlvo};
use std::sync::Arc;

/// The desktop's own list of layouts, and its pick.
pub(crate) trait Desk: Send + Sync {
    /// GNOME's input sources, each a type and an id; `None` when the portal will not say.
    fn gnome_sources(&self, t: &'static Table) -> Option<Vec<(String, String)>>;

    /// GNOME's sources in the order it last used them, the one in front first; `None` when the portal will not say.
    fn gnome_mru(&self, t: &'static Table) -> Option<Vec<(String, String)>>;

    /// KDE's kxkbrc text; `None` when it cannot be read.
    fn kxkbrc(&self, t: &'static Table) -> Option<String>;

    /// The place in `KWin`'s list of the layout in front; `None` when it could not be asked.
    fn kde_front(&self, t: &'static Table) -> Option<u32>;

    /// Asks `KWin` to switch to its layout at `index`; `None` when it could not be asked, else whether it switched.
    fn kde_pick(&self, t: &'static Table, index: u32) -> Option<bool>;
}

/// The X server's keyboard as XKB tells it, and the keymaps XKB names compile to.
pub(crate) trait Keyboard: Send + Sync {
    /// The server's XKB names; `None` when it keeps none.
    fn names(&self) -> Option<Rmlvo>;

    /// The server's names, else xkeyboard-config's default rules and model.
    fn names_or_default(&self) -> Option<Rmlvo>;

    /// The keyboard's effective group, which is its layout's place in the server's names.
    fn group(&self) -> Option<u32>;

    /// True while Caps Lock is on.
    fn caps_on(&self) -> bool;

    /// Locks the keyboard to group `group`; false when the server refused.
    fn lock_group(&self, group: u32) -> bool;

    /// The keymap `names` compile to; `None` when they do not.
    fn compile(&self, names: &Rmlvo) -> Option<Keymap>;
}

/// Wayland's EIS keyboard: the compositor's keymap, its group once said, and Caps Lock.
pub(crate) trait Front: Send + Sync {
    /// The keymap and its group now; `None` until the compositor says both.
    fn read(&self) -> Option<(Arc<Keymap>, u32)>;

    /// True while Caps Lock is on.
    fn caps_on(&self) -> bool;
}
