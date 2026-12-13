//! The source's Linux parts: the desktop over the session bus, the X server's XKB, and Wayland's EIS keyboard.

use super::super::desk::BusDesk;
use super::super::ports::Front;
use super::super::xkb::Xkb;
use super::{LinuxLayouts, Parts};
use crate::Desktop;
use crate::inject::Route;
use crate::keymap::{Keymap, Now};
use crate::wayland::{EisKeyboard, WaylandInput};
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

    /// The source for `desktop` on Wayland, the layout in front read from `input`'s keyboard and GNOME's binding
    /// pressed on it.
    #[must_use]
    pub fn wayland(desktop: Desktop, input: &WaylandInput) -> Self {
        let mut source = Self::new(desktop);
        let keyboard = input.keyboard();
        source.parts.front = Some(Arc::clone(&keyboard) as _);
        source.parts.keys = Some(keyboard);
        source
    }
}

/// The EIS keyboard as the layouts read it.
impl Front for EisKeyboard {
    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        Route::read(self)
    }

    fn caps_on(&self) -> bool {
        EisKeyboard::caps_on(self)
    }
}
