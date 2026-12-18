//! Answering for our copy (ICCCM 2): while we own the selection, each app that pastes asks for a target and we put its
//! bytes in that app's window, in pieces when they are large. Another app's copy ends it, and our bytes are wiped.

use super::Table;
use super::link::{Ids, Stop, atom, owner};
use super::offer::Offered;
use super::send::Sends;
use crate::x11::{X, lock};
use kx_module_api::Zeroizing;
use kx_module_api::ports::ClipError;
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use x11rb::connection::{Connection as _, RequestConnection as _};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, PropMode, Property,
    PropertyNotifyEvent, SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent,
    Window,
};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{CURRENT_TIME, NONE};

/// Our copy: what it offers, by target, on the connection that owns the selection.
pub(super) struct Copy {
    pub x: Arc<X>,
    pub ids: Ids,
    pub t: &'static Table,
    pub win: Window,
    held: Mutex<Vec<(Atom, Zeroizing<Vec<u8>>)>>,
}

impl Copy {
    /// An empty copy on `x`, whose window `win` owns the selection once something is put.
    pub(super) fn new(x: Arc<X>, ids: Ids, t: &'static Table, win: Window) -> Self {
        Self {
            x,
            ids,
            t,
            win,
            held: Mutex::default(),
        }
    }

    /// Offers `all` and takes the selection.
    ///
    /// # Errors
    /// `Refused` when the server gives it to us not.
    pub(super) fn put(&self, all: Vec<Offered>) -> Result<(), ClipError> {
        let named = all.into_iter().map(|(n, b)| Some((atom(&self.x, &n)?, b)));
        let held = named
            .collect::<Option<Vec<_>>>()
            .ok_or(ClipError::Refused)?;
        // Held until the selection is ours, so the late word of another app's copy cannot empty this one.
        let mut now = lock(&self.held);
        *now = held;
        let (win, what) = (self.win, self.ids.selection);
        let taken = self.x.conn.set_selection_owner(win, what, CURRENT_TIME);
        self.x.done(taken).map_err(|_| ClipError::Refused)?;
        let ours = owner(&self.x, &self.ids)? == win;
        drop(now);
        ours.then_some(()).ok_or(ClipError::Refused)
    }

    /// Answers the apps until `stop` is set or the server goes.
    pub(super) fn serve(&self, stop: &Stop) {
        let sends = RefCell::default();
        while let Ok(event) = self.x.conn.wait_for_event() {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            match event {
                Event::SelectionRequest(r) => self.answer(&r, &sends),
                Event::PropertyNotify(p) if p.state == Property::DELETE => {
                    self.next_piece(&p, &sends);
                }
                Event::SelectionClear(_) => self.lost(),
                _ => {}
            }
        }
        tracing::warn!("the clipboard writer lost the X server");
    }

    /// Wipes our copy once another app owns the selection; a word that waited while we took it back is old news.
    fn lost(&self) {
        let mut held = lock(&self.held);
        if owner(&self.x, &self.ids) != Ok(self.win) {
            held.clear();
        }
    }

    /// Puts what `r` asks for in its window and tells it, or that there is none; an asker gone meanwhile is left.
    fn answer(&self, r: &SelectionRequestEvent, sends: &RefCell<Sends>) {
        // An old client names no property, and means the target's own name (ICCCM 2.2).
        let place = if r.property == NONE {
            r.target
        } else {
            r.property
        };
        let given = if r.target == self.ids.multiple {
            self.several(r.requestor, place, sends)
        } else {
            self.give(r.requestor, r.target, place, sends)
        };
        let told = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: r.time,
            requestor: r.requestor,
            selection: r.selection,
            target: r.target,
            property: if given.is_ok() { place } else { NONE },
        };
        let mask = EventMask::NO_EVENT;
        let _ = self
            .x
            .done(self.x.conn.send_event(false, r.requestor, mask, told));
    }

    /// Puts target `what` in `place` of window `to`.
    fn give(&self, to: Window, what: Atom, place: Atom, sends: &RefCell<Sends>) -> Result<(), ()> {
        let held = lock(&self.held);
        if what == self.ids.targets {
            let ours = [self.ids.targets, self.ids.multiple];
            let all: Vec<Atom> = ours
                .into_iter()
                .chain(held.iter().map(|(a, _)| *a))
                .collect();
            return self.x.put(to, place, AtomEnum::ATOM, &all).map_err(drop);
        }
        let (_, bytes) = held.iter().find(|(a, _)| *a == what).ok_or(())?;
        if bytes.len() <= self.piece() {
            return self.put_bytes(to, place, what, bytes);
        }
        let size = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        let mut sends = sends.borrow_mut();
        sends.start((to, place), what, bytes.clone(), self.t.limits.sends);
        drop(held);
        self.hear(to, EventMask::PROPERTY_CHANGE)?;
        self.x.put(to, place, self.ids.incr, &[size]).map_err(drop)
    }

    /// Puts each target that `place` of window `to` lists, and marks there those we have not (ICCCM 2.6.2).
    fn several(&self, to: Window, place: Atom, sends: &RefCell<Sends>) -> Result<(), ()> {
        let mut pairs = self.x.longs(to, place).map_err(drop)?;
        for [what, into] in pairs.as_chunks_mut().0 {
            if self.give(to, *what, *into, sends).is_err() {
                *into = NONE;
            }
        }
        self.x.put(to, place, self.ids.pairs, &pairs).map_err(drop)
    }

    /// Puts the next piece of a large transfer, as `p` says its window took the last.
    fn next_piece(&self, p: &PropertyNotifyEvent, sends: &RefCell<Sends>) {
        let place = (p.window, p.atom);
        let mut sends = sends.borrow_mut();
        let Some((kind, bytes)) = sends.next(place, self.piece()) else {
            return;
        };
        let last = bytes.is_empty();
        let _ = self.put_bytes(p.window, p.atom, kind, bytes);
        if last && !sends.to(p.window) {
            let _ = self.hear(p.window, EventMask::NO_EVENT);
        }
    }

    /// The most bytes one property write of ours holds.
    fn piece(&self) -> usize {
        // Half of the server's longest request leaves room for the request around the bytes.
        self.t
            .limits
            .piece
            .min(self.x.conn.maximum_request_bytes() / 2)
    }

    /// Writes `bytes` of type `kind` as `place` on window `to`.
    fn put_bytes(&self, to: Window, place: Atom, kind: Atom, bytes: &[u8]) -> Result<(), ()> {
        let conn = &self.x.conn;
        let put = conn.change_property8(PropMode::REPLACE, to, place, kind, bytes);
        self.x.done(put).map_err(drop)
    }

    /// Hears `events` of window `to`, another app's, on our connection alone.
    fn hear(&self, to: Window, events: EventMask) -> Result<(), ()> {
        let aux = ChangeWindowAttributesAux::new().event_mask(events);
        let set = self.x.conn.change_window_attributes(to, &aux);
        self.x.done(set).map_err(drop)
    }
}
