//! The Wayland side of typing (P15, ADR-0075): the same press plans, sent as evdev codes on the portal's EIS keyboard in
//! the compositor's own keymap and the layout in front. A character that keymap cannot type is refused, as no client may
//! rebind a key.

use super::{alone, press_on, type_on, types_on};
use crate::wayland::{EisRoute, WaylandInput};
use crate::x11::Link;
use kx_module_api::Redacted;
use kx_module_api::ports::{InjectError, InputInjector, Scan, TextRoute};
use std::sync::Arc;

/// The injector on Wayland: the session's EIS keyboard, which types nothing until the user allows it.
pub struct EisInjector {
    route: Arc<EisRoute>,
    /// `XWayland`, which knows when the click on our window ends.
    pointer: Link,
}

impl EisInjector {
    /// The injector over `input`'s keyboard.
    #[must_use]
    pub fn new(input: &WaylandInput) -> Self {
        Self {
            route: input.route(),
            pointer: Link::default(),
        }
    }
}

impl InputInjector for EisInjector {
    fn tap(&self, key: Scan) -> Result<(), InjectError> {
        alone::tap(&self.route, || self.pointer.get().ok(), key)
    }

    fn chord(&self, held: &[Scan], key: Scan) -> Result<(), InjectError> {
        press_on(&*self.route, held, key)
    }

    fn text(&self, typed: &Redacted<String>, route: TextRoute) -> Result<(), InjectError> {
        type_on(&*self.route, typed.expose(), route)
    }

    fn types(&self, typed: &Redacted<String>, route: TextRoute) -> bool {
        types_on(&*self.route, typed.expose(), route)
    }

    /// Wayland names no other client's app, so the `key_apps` setting has none to match.
    fn target_app(&self) -> Option<String> {
        None
    }

    /// Wayland names no other client's window; with none, the keyboard's aim stays as it was.
    fn front_window(&self) -> Option<u64> {
        None
    }
}
