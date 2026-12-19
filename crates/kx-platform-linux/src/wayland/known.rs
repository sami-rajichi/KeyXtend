//! The EIS keyboard as every port types on it (P15, ADR-0075): until the compositor says which layout is in use, which
//! GNOME before 49 and KDE never do, the layout source names it, so a key is never planned in another layout.

use super::device::Keys;
use super::keyboard::Keyboard;
use crate::inject::{Op, Route};
use crate::keymap::{Keymap, Now};
use kx_module_api::ports::InjectError;
use std::sync::Arc;

/// Knows the layout in front by other means than EIS.
pub(crate) trait InFront: Send + Sync {
    /// The group of `map` that types as the layout in front; `None` when it is unknown or `map` lacks it.
    fn group_in(&self, map: &Keymap) -> Option<u32>;
}

/// The keyboard with the layout in front known from the start.
pub(crate) struct Known<W: Keys> {
    pub keyboard: Arc<Keyboard<W>>,
    pub front: Arc<dyn InFront>,
}

impl<W: Keys + Send> Route for Known<W>
where
    W::Id: Send,
{
    fn wake(&self) {
        self.keyboard.wake();
    }

    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        let seen = self.keyboard.seen()?;
        let group = seen.group.or_else(|| self.front.group_in(&seen.map));
        let now = Now {
            group: group.unwrap_or_default(),
            mix: seen.mix,
        };
        Some((seen.map, now))
    }

    fn spare(&self) -> Option<u8> {
        self.keyboard.spare()
    }

    fn send(&self, plan: &[Op]) -> Result<(), InjectError> {
        self.keyboard.send(plan)
    }
}
