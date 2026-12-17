//! Reading the selection: each target is asked of its owner, sized, then taken, in pieces when it is large (ICCCM 2.7),
//! through a hidden window of its own, so a late answer to one read never reaches the next.

use super::Table;
use super::link::{Ids, window};
use super::offer::paths;
use crate::x11::{X, next_event};
use kx_module_api::Redacted;
use kx_module_api::ports::{ClipError, ClipPart};
use kx_platform::clip::{Kind, Want, carries};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;
use x11rb::connection::Connection as _;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, EventMask, Property, Window};
use x11rb::{CURRENT_TIME, NONE};

/// The bytes in one unit a property read counts in, and the units that read any piece whole; the server bounds each
/// by its longest request.
const UNIT: u32 = 4;
const WHOLE: u32 = u32::MAX / UNIT;

/// An answer waiting in our window's property: its size, and whether it comes in pieces.
#[derive(Copy, Clone)]
struct Waiting {
    size: u64,
    pieces: bool,
}

/// One read of the selection; other events it meets go to `later`.
pub(super) struct Reader<'a> {
    x: &'a X,
    ids: &'a Ids,
    t: &'a Table,
    win: Window,
    waiting: RefCell<HashMap<Atom, Waiting>>,
    later: &'a RefCell<VecDeque<Event>>,
    /// The most bytes a transfer in pieces may bring, and how many one past it brought.
    cap: u64,
    over: Cell<Option<u64>>,
}

impl Drop for Reader<'_> {
    fn drop(&mut self) {
        // The window's end drops any answer left in it; the server may be gone already.
        let _ = self.x.conn.destroy_window(self.win);
        let _ = self.x.conn.flush();
    }
}

impl<'a> Reader<'a> {
    /// A read on `x` that takes `cap` bytes at most of each target.
    ///
    /// # Errors
    /// `Refused` when the server gives no window.
    pub(super) fn new(
        x: &'a X,
        ids: &'a Ids,
        t: &'a Table,
        later: &'a RefCell<VecDeque<Event>>,
        cap: u64,
    ) -> Result<Self, ClipError> {
        Ok(Self {
            x,
            ids,
            t,
            win: window(x, EventMask::PROPERTY_CHANGE)?,
            waiting: RefCell::default(),
            later,
            cap,
            over: Cell::new(None),
        })
    }

    /// The targets the owner offers; `None` when it did not answer in time.
    pub(super) fn targets(&self) -> Option<Vec<Atom>> {
        let size = self.size(self.ids.targets)?;
        let bytes = self.take(self.ids.targets, size)?;
        let (units, _) = bytes.as_chunks::<4>();
        Some(units.iter().map(|b| u32::from_ne_bytes(*b)).collect())
    }

    /// The size of target `id`, asked of the owner now; `None` when it has none or did not answer in time.
    pub(super) fn size(&self, id: Atom) -> Option<u64> {
        let (x, i) = (self.x, self.ids);
        let ask = x
            .conn
            .convert_selection(self.win, i.selection, id, id, CURRENT_TIME);
        x.done(ask).ok()?;
        let answered = self.wait(|e| match e {
            Event::SelectionNotify(n) if n.requestor == self.win && n.target == id => {
                Some(n.property != NONE)
            }
            _ => None,
        })?;
        if !answered {
            return None;
        }
        let head = x
            .conn
            .get_property(false, self.win, id, AtomEnum::ANY, 0, 1);
        let head = x.reply(head).ok()?;
        let pieces = head.type_ == i.incr;
        let first = head.value32().and_then(|mut v| v.next()).unwrap_or(0);
        let size = if pieces {
            first.into()
        } else {
            u64::try_from(head.value.len()).ok()? + u64::from(head.bytes_after)
        };
        let waiting = Waiting { size, pieces };
        self.waiting.borrow_mut().insert(id, waiting);
        Some(size)
    }

    /// The bytes of target `id`, sized before; `None` when they could not be read in time or passed the cap.
    pub(super) fn take(&self, id: Atom, size: u64) -> Option<Vec<u8>> {
        let waiting = self.waiting.borrow_mut().remove(&id)?;
        if waiting.pieces {
            return self.pieces(id);
        }
        let units = u32::try_from(size / u64::from(UNIT) + 1).ok()?;
        Some(self.grab(id, units)?.1)
    }

    /// The property `id` of our window, read whole and deleted, as its type and bytes; a missing one has type `NONE`.
    fn grab(&self, id: Atom, units: u32) -> Option<(Atom, Vec<u8>)> {
        let ask = self
            .x
            .conn
            .get_property(true, self.win, id, AtomEnum::ANY, 0, units);
        let got = self.x.reply(ask).ok()?;
        Some((got.type_, got.value))
    }

    /// A transfer in pieces: deleting the property asks for the next one, and an empty one ends it.
    fn pieces(&self, id: Atom) -> Option<Vec<u8>> {
        self.x
            .done(self.x.conn.delete_property(self.win, id))
            .ok()?;
        let mut all = Vec::new();
        loop {
            self.wait(|e| match e {
                Event::PropertyNotify(p) if p.window == self.win && p.atom == id => {
                    (p.state == Property::NEW_VALUE).then_some(())
                }
                _ => None,
            })?;
            let (kind, piece) = self.grab(id, WHOLE)?;
            // News of a property already taken, such as the one that announced the pieces.
            if kind == NONE {
                continue;
            }
            if piece.is_empty() {
                return Some(all);
            }
            all.extend_from_slice(&piece);
            let total = u64::try_from(all.len()).ok()?;
            if total > self.cap {
                self.over.set(Some(total));
                return None;
            }
        }
    }

    /// Waits for what `want` takes from an event, the table's time at most; other events are kept for later, but for our
    /// own properties' news.
    fn wait<T>(&self, want: impl Fn(&Event) -> Option<T>) -> Option<T> {
        let until = Instant::now() + self.t.limits.reply();
        loop {
            let event = next_event(self.x, until).ok()??;
            if let Some(got) = want(&event) {
                return Some(got);
            }
            if !matches!(event, Event::PropertyNotify(_) | Event::SelectionNotify(_)) {
                self.later.borrow_mut().push_back(event);
            }
        }
    }

    /// How many bytes a transfer past the cap had brought.
    pub(super) fn over(&self) -> Option<u64> {
        self.over.get()
    }

    /// True when the copy offering `held` holds `token`, this run's own.
    pub(super) fn ours(&self, held: &[Atom], token: Option<&[u8]>) -> bool {
        let own = self.ids.own;
        let Some(token) = token.filter(|_| held.contains(&own)) else {
            return false;
        };
        let bytes = self.size(own).and_then(|size| self.take(own, size));
        bytes.is_some_and(|b| carries(&b, token))
    }

    /// True when the copy offering `held` asks to be left out: our lent mark, or the password managers' hint. A hint
    /// that cannot be read counts, so a failure never reads a marked copy.
    pub(super) fn marked(&self, held: &[Atom]) -> bool {
        let (hint, secret) = (self.ids.hint, self.t.marks.secret.as_bytes());
        let hinted = || {
            let bytes = self.size(hint).and_then(|size| self.take(hint, size));
            bytes.is_none_or(|b| carries(&b, secret))
        };
        held.contains(&self.ids.lent) || (held.contains(&hint) && hinted())
    }

    /// The part `want` names, sized before; `None` when it cannot be read or holds nothing.
    pub(super) fn part(&self, want: Want) -> Option<ClipPart> {
        let size = self.waiting.borrow().get(&want.format)?.size;
        let bytes = self.take(want.format, size)?;
        if bytes.is_empty() {
            return None;
        }
        Some(match want.kind {
            Kind::Text => ClipPart::Text(Redacted::new(text(&bytes)?)),
            Kind::Html => ClipPart::Html(Redacted::new(bytes)),
            Kind::Rtf => ClipPart::Rtf(Redacted::new(bytes)),
            Kind::Image(codec) => ClipPart::Image {
                codec,
                bytes: Redacted::new(bytes),
            },
            Kind::Files => {
                let files = Some(paths(&bytes)).filter(|p| !p.is_empty())?;
                ClipPart::Files(Redacted::new(files))
            }
        })
    }
}

/// The text in `bytes` before a closing NUL, which some apps add; `None` when nothing is left.
pub(super) fn text(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().rposition(|&b| b != 0)? + 1;
    Some(String::from_utf8_lossy(&bytes[..end]).into_owned())
}
