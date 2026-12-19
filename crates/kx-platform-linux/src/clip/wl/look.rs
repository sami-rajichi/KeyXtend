//! One look at the copy on offer: each mime name is read through a pipe at most once, then told as the shared rules
//! say, so a copy reads the same here as through X11.

use super::super::mimes::Mimes;
use super::super::offer::decoded;
use super::super::writer::token;
use super::super::{TABLE, Table};
use super::link::{Link, Sel};
use super::pipe::{Drained, drain, pipe};
use kx_module_api::ports::{ClipError, ClipNote, ClipPart};
use kx_module_api::{Secret, Zeroizing};
use kx_platform::clip::{Kept, Want, capped, carries, gather, kept, most_bytes, told};
use std::cell::RefCell;
use std::collections::HashMap;
use std::os::fd::AsFd;

/// A look at `sel` over `link`, with what each read brought until its part is taken.
pub(super) struct Look<'a> {
    link: &'a Link,
    sel: &'a Sel,
    mimes: &'a Mimes,
    t: &'static Table,
    read: RefCell<HashMap<u32, Drained>>,
}

impl<'a> Look<'a> {
    /// A look at the copy `sel` on offer over `link`.
    pub(super) fn new(link: &'a Link, sel: &'a Sel, mimes: &'a Mimes, t: &'static Table) -> Self {
        Self {
            link,
            sel,
            mimes,
            t,
            read: RefCell::default(),
        }
    }

    /// The note of this copy, read within `cap` bytes in all.
    pub(super) fn note(&self, cap: u64) -> ClipNote {
        let held = self.mimes.held(&self.sel.mimes);
        let (ours, marked) = self.marks(&held);
        match kept(ours, !ours && marked) {
            Some(Kept::Ours) => return ClipNote::Ours,
            Some(Kept::Marked) => return ClipNote::Marked { app: None },
            None => {}
        }
        let wants = self.mimes.formats.pick(&held);
        told(
            gather(&wants, cap, |id| self.size(id, cap), |w| self.part(w)),
            None,
        )
    }

    /// The copy's text, refused past `max_chars`; with `unmarked`, only when no private mark but our own is on it.
    ///
    /// # Errors
    /// `Marked` when such a mark is there, `TooLong` past the cap, `Io` when it cannot be read.
    pub(super) fn text(
        &self,
        max_chars: usize,
        unmarked: bool,
    ) -> Result<Option<Secret>, ClipError> {
        let held = self.mimes.held(&self.sel.mimes);
        let (ours, marked) = self.marks(&held);
        if unmarked && (held.contains(&self.mimes.lent) || (!ours && marked)) {
            return Err(ClipError::Marked);
        }
        let Some(id) = self.mimes.formats.text(&held) else {
            return Ok(None);
        };
        match self.fetch(id, most_bytes(max_chars)) {
            Drained::Whole(bytes) => capped(&Zeroizing::new(bytes), max_chars),
            Drained::Over(_) => Err(ClipError::TooLong),
            Drained::Lost => Err(ClipError::Io),
        }
    }

    /// Whether the copy offering `held` carries this run's token, and whether it asks to be left out: our lent mark,
    /// or the password managers' hint, which counts when it cannot be read.
    fn marks(&self, held: &[u32]) -> (bool, bool) {
        let m = self.mimes;
        let starts = |id: u32, mark: &[u8]| match self
            .fetch(id, u64::try_from(mark.len()).unwrap_or(u64::MAX))
        {
            Drained::Whole(bytes) => Some(carries(&bytes, mark)),
            Drained::Over(_) | Drained::Lost => None,
        };
        let ours =
            token().is_some_and(|tk| held.contains(&m.own) && starts(m.own, tk) == Some(true));
        let secret = self.t.marks.secret.as_bytes();
        let hinted = || starts(m.hint, secret) != Some(false);
        (
            ours,
            held.contains(&m.lent) || (held.contains(&m.hint) && hinted()),
        )
    }

    /// Reads mime `id` within `cap` and keeps it for `part`; its size, or `None` when it could not be read.
    fn size(&self, id: u32, cap: u64) -> Option<u64> {
        let got = self.fetch(id, cap);
        let size = match &got {
            Drained::Whole(bytes) => u64::try_from(bytes.len()).ok()?,
            Drained::Over(at_least) => *at_least,
            Drained::Lost => return None,
        };
        self.read.borrow_mut().insert(id, got);
        Some(size)
    }

    /// The part `want` names, read whole by `size` before.
    fn part(&self, want: Want) -> Option<ClipPart> {
        match self.read.borrow_mut().remove(&want.format)? {
            Drained::Whole(bytes) => decoded(want.kind, bytes),
            Drained::Over(_) | Drained::Lost => None,
        }
    }

    /// What the copy's app sends for mime `id`, within `cap`.
    fn fetch(&self, id: u32, cap: u64) -> Drained {
        let (Some(name), Some((ours, theirs))) = (self.mimes.name(id), pipe()) else {
            return Drained::Lost;
        };
        self.sel.offer.receive(name.to_owned(), theirs.as_fd());
        let sent = self.link.conn.flush();
        drop(theirs);
        if sent.is_err() {
            return Drained::Lost;
        }
        let l = &self.t.limits;
        drain(&ours, cap, l.piece, l.reply())
    }
}

/// The text on the clipboard now, read over a connection of its own.
///
/// # Errors
/// `Refused` without data control, else as `Look::text`.
pub(super) fn now_text(max_chars: usize, unmarked: bool) -> Result<Option<Secret>, ClipError> {
    let t: &'static Table = TABLE.as_ref().ok_or(ClipError::Refused)?;
    let mimes = Mimes::of(t).ok_or(ClipError::Refused)?;
    let link = Link::open(t)?;
    let Some(sel) = link.state.now.as_ref() else {
        return Ok(None);
    };
    Look::new(&link, sel, &mimes, t).text(max_chars, unmarked)
}
