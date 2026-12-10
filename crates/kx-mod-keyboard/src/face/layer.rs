//! The Shortcuts key on the face (spec §4.2): it shows or hides the layer, whose hidden side keys are then no keys, as
//! every side key is with the side block off; showing it while the pad scrolls stops the pad, whose Stop leaves the
//! screen, and ends the pointer's hover on it. As in `bus.rs`, nothing is sent while the face's lock is held.

use super::inner::Inner;
use super::{Face, REDRAW};
use kx_module_api::ports::{FaceError, FaceReply, ScrollStop};

impl Face {
    /// A click on the Shortcuts key: shows or hides the layer and redraws both; with nothing to show it does nothing.
    /// Right-click and Grab keep their modes, which the badge shows.
    pub(super) fn flip(&self) -> FaceReply {
        let (flipped, stop) = {
            let mut inner = self.lock();
            let flipped = inner.flip();
            let stop = flipped && inner.layered() && inner.scrolling();
            (flipped, stop.then(|| inner.bus()))
        };
        if let Some(bus) = stop {
            // The pad's events need no capability, so none is refused.
            let _ = bus.publish(&ScrollStop);
        }
        if !flipped {
            return FaceReply::default();
        }
        // The pad hid under a pointer resting on it: the scroll module hears it left.
        self.peek();
        REDRAW
    }

    /// True when side key `id` is no key now: the side block is off, or the layer shows and hides every side key but
    /// the Shortcuts key.
    pub(super) fn hides(&self, inner: &Inner, id: &str) -> bool {
        let off = !inner.side() && self.spec.is_side(id);
        off || (inner.layered() && self.spec.layer_hides(id))
    }

    /// Refuses a key that is neither on the board nor drawn by the layer now, or that is hidden, changing nothing,
    /// since the UI redraws nothing on an error.
    pub(super) fn known(&self, id: &str) -> Result<(), FaceError> {
        let inner = self.lock();
        let board = self.keys.iter().any(|k| k.id == id) && !self.hides(&inner, id);
        if board || inner.drawn(id) {
            Ok(())
        } else {
            Err(FaceError::UnknownKey)
        }
    }
}
