//! The source's Linux parts: the desktop over the session bus, the X server's XKB, and Wayland's EIS keyboard.

use super::super::desk::BusDesk;
use super::super::ports::Front;
use super::super::xkb::Xkb;
use super::{LinuxLayouts, Parts};
use crate::Desktop;
use crate::keymap::Keymap;
use crate::wayland::EisKeyboard;
use kx_platform::SteadyClock;
use std::sync::Arc;

impl LinuxLayouts {
    /// The source for `desktop` on X11, which connects at its first call and presses GNOME's binding by `XTest`.
    #[must_use]
    pub fn new(desktop: Desktop) -> Self {
        let xkb = Arc::new(Xkb::default());
        let parts = Parts {
            desk: Arc::new(BusDesk::default()),
            keyboard: Arc::clone(&xkb) as _,
            front: None,
            keys: Some(xkb),
            clock: Arc::new(SteadyClock::new()),
        };
        Self::with(desktop, parts)
    }

    /// The source for `desktop` on Wayland, GNOME's binding pressed on `keyboard`, which names the layout in front on a
    /// desktop that will not.
    pub(crate) fn wayland(desktop: Desktop, keyboard: &Arc<EisKeyboard>) -> Self {
        let mut source = Self::new(desktop);
        source.parts.front = Some(Arc::clone(keyboard) as _);
        source.parts.keys = Some(Arc::clone(keyboard) as _);
        source
    }
}

/// The EIS keyboard as the layouts read it.
impl Front for EisKeyboard {
    fn read(&self) -> Option<(Arc<Keymap>, u32)> {
        let seen = self.seen()?;
        Some((seen.map, seen.group?))
    }

    fn caps_on(&self) -> bool {
        EisKeyboard::caps_on(self)
    }
}
