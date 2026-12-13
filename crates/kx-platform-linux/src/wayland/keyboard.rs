//! The keyboard device the EIS thread follows, shared with the senders (P15, ADR-0075): empty until the compositor gives
//! a keyboard, and again once it goes or a write fails, which also shuts the link. Pure over its wire, so tested
//! everywhere; keys go out on the sender's own thread, under this lock.

use super::device::{Held, Wire, emit, keys};
use crate::inject::{Op, Route, none_sent};
use crate::keycodes::KEYCODES;
use crate::keymap::{Keymap, LOCK, Now};
use kx_module_api::ports::InjectError;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One keyboard device: the compositor's name for it, its state, and the wire its keys go on.
pub(super) struct Live<W: Wire> {
    pub id: W::Id,
    pub held: Held,
    pub wire: W,
}

/// The keyboard device, while the compositor gives one.
pub(crate) struct Keyboard<W: Wire>(Mutex<Option<Live<W>>>);

impl<W: Wire> Default for Keyboard<W> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

impl<W: Wire> Keyboard<W> {
    /// The device in use, locked; a lock a panic left behind still holds plain data, so it is taken as it is.
    fn kept(&self) -> MutexGuard<'_, Option<Live<W>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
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

    /// True while Caps Lock is on, by the compositor's modifiers.
    pub(crate) fn caps_on(&self) -> bool {
        self.state().is_some_and(|(_, now)| now.mix & LOCK != 0)
    }

    /// The keymap and the state now, while there is a device.
    fn state(&self) -> Option<(Arc<Keymap>, Now)> {
        let kept = self.kept();
        kept.as_ref()
            .map(|l| (Arc::clone(&l.held.map), l.held.now()))
    }
}

/// The compositor's keyboard as a route: its keymap and state, no keycode to borrow, and EIS.
impl<W: Wire + Send> Route for Keyboard<W>
where
    W::Id: Send,
{
    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        self.state()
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
            return Ok(());
        }
        // Keys the compositor did not take may leave Ctrl or Shift down; the shut link lets them go.
        live.wire.close();
        *kept = None;
        tracing::warn!("the compositor took no keys in time, so typing on Wayland stopped");
        Err(refused)
    }
}
