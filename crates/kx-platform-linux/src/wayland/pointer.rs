//! The pointer device the EIS thread follows, shared with the scroll target (P15, ADR-0083): empty until the compositor
//! gives a pointer, and again once it goes or a write fails, when the next scroll asks for another. It only goes to a
//! place, turns the wheel and comes back.

use super::again::Again;
use super::back;
use super::device::Wheel;
use crate::scroll;
use kx_module_api::ports::Dir;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One pointer device: the compositor's name for it, whether it may send now, and its wire.
pub(super) struct Live<W: Wheel> {
    pub id: W::Id,
    pub resumed: bool,
    pub wire: W,
}

/// One trip: there, the wheel, and back.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Trip {
    /// How far the target is, in the compositor's pixels.
    pub away: [f64; 2],
    /// The way the wheel turns.
    pub dir: Dir,
    /// How many notches it turns.
    pub notches: u32,
    /// The wheel moves a hair first, for an X11 app takes the first turn after the pointer came as where it starts.
    pub nudge: bool,
}

/// The pointer device, while the compositor gives one.
pub(crate) struct Pointer<W: Wheel> {
    live: Mutex<Option<Live<W>>>,
    again: Arc<Again>,
}

impl<W: Wheel> Pointer<W> {
    /// No device yet; `again` brings back one that went.
    pub(super) const fn new(again: Arc<Again>) -> Self {
        Self {
            live: Mutex::new(None),
            again,
        }
    }

    /// The device in use, locked; a lock a panic left behind still holds plain data, so it is taken as it is.
    fn kept(&self) -> MutexGuard<'_, Option<Live<W>>> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Points through `live` from now on.
    pub(super) fn set(&self, live: Live<W>) {
        *self.kept() = Some(live);
    }

    /// Stops pointing.
    pub(super) fn clear(&self) {
        *self.kept() = None;
    }

    /// Stops pointing when device `id` is the one in use.
    pub(super) fn gone(&self, id: &W::Id) {
        let mut kept = self.kept();
        if kept.as_ref().is_some_and(|l| l.id == *id) {
            *kept = None;
        }
    }

    /// Device `id` may send from now on, or not.
    pub(super) fn resume(&self, id: &W::Id, on: bool) {
        if let Some(live) = self.kept().as_mut().filter(|l| l.id == *id) {
            live.resumed = on;
        }
    }

    /// True while there is a device that may send.
    fn ready(&self) -> bool {
        self.kept().as_ref().is_some_and(|l| l.resumed)
    }

    /// Makes `trip` in one write; false with no device, or when the compositor did not take it, which shuts the link.
    pub(crate) fn turn(&self, trip: Trip) -> bool {
        self.again.want(|| self.ready(), back());
        let mut kept = self.kept();
        let (Some(live), Some(t)) = (kept.as_mut().filter(|l| l.resumed), scroll::TABLE.as_ref())
        else {
            return false;
        };
        let wire = &mut live.wire;
        let away = trip.away;
        let moves = away.iter().any(|d| d.abs() > 0.0);
        wire.start();
        if moves {
            wire.go(away);
        }
        if trip.nudge {
            wire.nudge(t.eis.nudge(trip.dir));
        }
        for _ in 0..trip.notches {
            wire.notch(t.eis.step(trip.dir));
        }
        if moves {
            wire.go(away.map(|d| -d));
        }
        wire.stop();
        if wire.flush() {
            return true;
        }
        wire.close();
        *kept = None;
        tracing::warn!("the compositor took no pointer in time, so Wayland's link was shut");
        false
    }
}
