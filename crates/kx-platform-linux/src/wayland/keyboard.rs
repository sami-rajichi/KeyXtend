//! The keyboard device the EIS thread follows, shared with the senders (P15, ADR-0075): empty until the compositor gives
//! a keyboard, and again once it goes or a write fails, which also shuts the link; the next key then asks for another.
//! Caps Lock comes from the compositor, else the keyboards' lights, else our own presses.

use super::again::Again;
use super::device::{Held, Keys, emit, keys};
use super::{back, lights};
use crate::inject::{Op, Route, none_sent};
use crate::keycodes::KEYCODES;
use crate::keymap::{self, Keymap, LOCK, Now};
use kx_module_api::ports::InjectError;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One keyboard device: the compositor's name for it, its state, and the wire its keys go on.
pub(super) struct Live<W: Keys> {
    pub id: W::Id,
    pub held: Held,
    pub wire: W,
}

/// Says whether Caps Lock's light is on; `None` without one.
pub(super) type Light = fn() -> Option<bool>;

/// What the keyboard knows now: its keymap, the group once the compositor said it, and the modifier mix.
pub(crate) struct Seen {
    pub map: Arc<Keymap>,
    pub group: Option<u32>,
    pub mix: u8,
}

/// The keyboard device, while the compositor gives one.
pub(crate) struct Keyboard<W: Keys> {
    live: Mutex<Option<Live<W>>>,
    light: Light,
    /// Caps Lock as our own presses left it, for a PC with no such light.
    caps: AtomicBool,
    again: Arc<Again>,
}

impl<W: Keys> Default for Keyboard<W> {
    fn default() -> Self {
        Self::new(lights::caps, Arc::default())
    }
}

impl<W: Keys> Keyboard<W> {
    /// No device yet, Caps Lock read from `light` until the compositor says it; `again` brings back one that went.
    pub(super) fn new(light: Light, again: Arc<Again>) -> Self {
        Self {
            live: Mutex::new(None),
            light,
            caps: AtomicBool::new(false),
            again,
        }
    }

    /// The device in use, locked; a lock a panic left behind still holds plain data, so it is taken as it is.
    fn kept(&self) -> MutexGuard<'_, Option<Live<W>>> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// True while there is a device that may send.
    pub(super) fn ready(&self) -> bool {
        self.kept().as_ref().is_some_and(|l| l.held.resumed)
    }

    /// Types through `live` from now on.
    pub(super) fn set(&self, live: Live<W>) {
        *self.kept() = Some(live);
    }

    /// Stops typing.
    pub(super) fn clear(&self) {
        *self.kept() = None;
    }

    /// Stops typing when device `id` is the one in use.
    pub(super) fn gone(&self, id: &W::Id) {
        let mut kept = self.kept();
        if kept.as_ref().is_some_and(|l| l.id == *id) {
            *kept = None;
        }
    }

    /// Changes the state of device `id` by `change` when it is the one in use.
    pub(super) fn update(&self, id: &W::Id, change: impl FnOnce(&mut Held)) {
        if let Some(live) = self.kept().as_mut().filter(|l| l.id == *id) {
            change(&mut live.held);
        }
    }

    /// True while Caps Lock is on.
    pub(crate) fn caps_on(&self) -> bool {
        self.seen().is_some_and(|s| s.mix & LOCK != 0)
    }

    /// The keymap and the state now, while there is a device.
    pub(crate) fn seen(&self) -> Option<Seen> {
        let kept = self.kept();
        let held = &kept.as_ref()?.held;
        let (map, said) = (Arc::clone(&held.map), held.said);
        drop(kept);
        let mix = said.map_or_else(|| self.unsaid(), |now| now.mix);
        let group = said.map(|now| now.group);
        Some(Seen { map, group, mix })
    }

    /// The modifier mix while the compositor says none: Caps Lock alone, by its light, else by our own presses.
    fn unsaid(&self) -> u8 {
        let on = (self.light)().unwrap_or_else(|| self.caps.load(Ordering::Relaxed));
        if on { LOCK } else { 0 }
    }

    /// Turns our own note of Caps Lock over for each press of its key in `plan` on `map`.
    fn note_caps(&self, plan: &[Op], map: &Keymap) {
        let key = keymap::TABLE.as_ref().map(|t| t.keys.caps);
        let key = key.and_then(|sym| map.base_key(sym, 0));
        let pressed = |op: &&Op| key.is_some_and(|k| **op == Op::Down(k));
        let odd = plan.iter().filter(pressed).count() % 2 == 1;
        self.caps.fetch_xor(odd, Ordering::Relaxed);
    }
}

/// The compositor's keyboard as a route: its keymap and state, the first group until one is said, no keycode to borrow,
/// and EIS.
impl<W: Keys + Send> Route for Keyboard<W>
where
    W::Id: Send,
{
    fn wake(&self) {
        self.again.want(|| self.ready(), back());
    }

    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        let seen = self.seen()?;
        let group = seen.group.unwrap_or_default();
        Some((
            seen.map,
            Now {
                group,
                mix: seen.mix,
            },
        ))
    }

    fn spare(&self) -> Option<u8> {
        None
    }

    fn send(&self, plan: &[Op]) -> Result<(), InjectError> {
        let refused = none_sent(plan.len());
        let codes = KEYCODES.as_ref().ok_or(refused)?;
        let keys = keys(plan, codes).ok_or(refused)?;
        let mut kept = self.kept();
        let live = kept.as_mut().filter(|l| l.held.resumed).ok_or(refused)?;
        if emit(&keys, &mut live.wire) {
            self.note_caps(plan, &live.held.map);
            return Ok(());
        }
        // Keys the compositor did not take may leave Ctrl or Shift down; the shut link lets them go.
        live.wire.close();
        *kept = None;
        tracing::warn!(
            "the compositor took no keys in time, so typing on Wayland waits for the next one"
        );
        Err(refused)
    }
}
