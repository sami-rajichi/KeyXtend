//! The X server's keyboard as XKB tells it (P15): its XKB names, its state, the group lock, and the keymap the names
//! compile to, kept until the names change. The layouts, the typing and the shortcuts each hold one.

use super::TABLE as LAYOUTS;
use super::ports::Keyboard;
use super::ready::Ready;
use crate::keymap::{self, Keymap, Now, Rmlvo};
use crate::x11::{Link, X, lock};
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::UiError;
use std::sync::{Arc, Mutex};
use x11rb::protocol::xkb::{ConnectionExt as _, Group, ID};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, ModMask};

/// The X server's keyboard over a connection made at its first use.
#[derive(Default)]
pub(crate) struct Xkb {
    link: Link,
    /// The connection the XKB extension answered its version on.
    ready: Ready<X>,
    /// The last names compiled and their keymap.
    kept: Mutex<Option<(Rmlvo, Arc<Keymap>)>>,
}

impl Xkb {
    /// The connection, with XKB set up once on each one.
    ///
    /// # Errors
    /// `Refused` when there is no X server or it lacks XKB.
    pub(crate) fn x(&self) -> Result<Arc<X>, UiError> {
        let t = &LAYOUTS.as_ref().ok_or(UiError::Refused(NOT_BUILT))?.x11;
        let setup = |x: &X| -> Result<bool, UiError> {
            let said = x.reply(x.conn.xkb_use_extension(t.major, t.minor))?;
            Ok(said.supported)
        };
        self.ready
            .on(self.link.get()?, setup, || UiError::Refused(NOT_BUILT))
    }

    /// The keyboard's effective group and modifiers now.
    fn state(&self) -> Option<(u32, u16)> {
        let x = self.x().ok()?;
        let state = x
            .reply(x.conn.xkb_get_state(ID::USE_CORE_KBD.into()))
            .ok()?;
        Some((u32::from(u8::from(state.group)), u16::from(state.mods)))
    }

    /// The keyboard's group and modifier mix now, read through `map`'s modifier masks.
    pub(crate) fn now(&self, map: &Keymap) -> Option<Now> {
        let (group, mods) = self.state()?;
        let mix = map.mix(u32::from(mods));
        Some(Now { group, mix })
    }

    /// The keymap `names` compile to, compiled once while the names stay the same.
    pub(crate) fn keymap(&self, names: &Rmlvo) -> Option<Arc<Keymap>> {
        let mut kept = lock(&self.kept);
        if let Some((_, map)) = kept.as_ref().filter(|(n, _)| n == names) {
            return Some(Arc::clone(map));
        }
        let map = Arc::new(keymap::compile(names)?);
        *kept = Some((names.clone(), Arc::clone(&map)));
        Some(map)
    }
}

impl Keyboard for Xkb {
    fn names(&self) -> Option<Rmlvo> {
        let x = self.x().ok()?;
        let table = LAYOUTS.as_ref()?;
        let ask = x.conn.intern_atom(true, table.x11.names.as_bytes());
        let atom = x.reply(ask).ok()?.atom;
        if atom == u32::from(AtomEnum::NONE) {
            return None;
        }
        super::names::from_x11(&x.bytes(x.root, atom).ok()?, table)
    }

    /// The server's names, else xkeyboard-config's default rules and model with its default layout.
    fn names_or_default(&self) -> Option<Rmlvo> {
        let fallback = || {
            let d = &keymap::TABLE.as_ref()?.defaults;
            Some(Rmlvo {
                rules: d.rules.clone(),
                model: d.model.clone(),
                ..Rmlvo::default()
            })
        };
        self.names().or_else(fallback)
    }

    fn group(&self) -> Option<u32> {
        self.state().map(|(group, _)| group)
    }

    /// By X11's own Lock modifier.
    fn caps_on(&self) -> bool {
        let lock = u16::from(ModMask::LOCK);
        self.state().is_some_and(|(_, mods)| mods & lock != 0)
    }

    /// As XKB's `LatchLockState` does for any client.
    fn lock_group(&self, group: u32) -> bool {
        let Ok(x) = self.x() else {
            return false;
        };
        let Ok(group) = u8::try_from(group) else {
            return false;
        };
        let none = ModMask::from(0u16);
        let ask = x.conn.xkb_latch_lock_state(
            ID::USE_CORE_KBD.into(),
            none,
            none,
            true,
            Group::from(group),
            none,
            false,
            0,
        );
        x.done(ask).is_ok()
    }

    fn compile(&self, names: &Rmlvo) -> Option<Keymap> {
        keymap::compile(names)
    }
}
