//! One look at a copy: its types, its marks and its parts, each read once.

use super::board::{Board, paths};
use super::{Table, writer::token};
use crate::front;
use kx_module_api::Redacted;
use kx_module_api::ports::{AppRef, ClipNote, ClipPart};
use kx_platform::clip::{Formats, Kept, Kind, Want, carries, gather, kept, text, told};
use objc2::rc::Retained;
use objc2_foundation::NSData;
use std::cell::RefCell;
use std::collections::HashMap;

/// A copy on the pasteboard.
pub(super) struct Reader<'a> {
    board: &'a Board,
    t: &'a Table,
    held: Vec<String>,
    /// The bytes sized and not yet taken, by their type's number, so an app makes each only once.
    sized: RefCell<HashMap<u32, Retained<NSData>>>,
}

impl<'a> Reader<'a> {
    /// The copy `board` holds now.
    pub(super) fn new(board: &'a Board, t: &'a Table) -> Self {
        Self {
            board,
            t,
            held: board.held(),
            sized: RefCell::default(),
        }
    }

    /// What it tells, its parts together at most `cap` bytes, read by `formats`.
    pub(super) fn note(&self, formats: &Formats, cap: u64) -> ClipNote {
        let app = self.app();
        if self.held.is_empty() {
            return ClipNote::Cleared { app };
        }
        match kept(self.ours(), self.t.marks.on(&self.held)) {
            Some(Kept::Ours) => return ClipNote::Ours,
            Some(Kept::Marked) => return ClipNote::Marked { app },
            None => {}
        }
        let wants = formats.pick(&self.t.types.known(&self.held));
        let found = gather(&wants, cap, |id| self.size(id), |want| self.part(want));
        told(found, app)
    }

    /// True when a mark whose mere presence asks to be left alone is there; of ours, only a lent write has one.
    pub(super) fn private(&self) -> bool {
        let lent = self.held.contains(&self.t.marks.lent);
        lent || (!self.ours() && self.t.marks.on(&self.held))
    }

    /// The type to read its text from.
    pub(super) fn text(&self, formats: &Formats) -> Option<u32> {
        formats.text(&self.t.types.known(&self.held))
    }

    /// True when it holds this run's token.
    fn ours(&self) -> bool {
        let own = &self.t.marks.own;
        let held = || self.board.data(own).map(|d| d.to_vec());
        token().is_some_and(|token| {
            self.held.contains(own) && held().is_some_and(|b| carries(&b, token))
        })
    }

    /// How many bytes type `id` holds, kept for the read.
    pub(super) fn size(&self, id: u32) -> Option<u64> {
        let name = self.t.types.name(id)?;
        let data = if self.t.types.is_file(name) {
            self.board.lines(name)
        } else {
            self.board.data(name)
        }?;
        let size = u64::try_from(data.len()).ok();
        self.sized.borrow_mut().insert(id, data);
        size
    }

    /// The bytes of type `id`, sized before.
    pub(super) fn take(&self, id: u32) -> Option<Vec<u8>> {
        let data = self.sized.borrow_mut().remove(&id)?;
        Some(data.to_vec()).filter(|b| !b.is_empty())
    }

    /// The part `want` names; `None` when it holds nothing.
    fn part(&self, want: Want) -> Option<ClipPart> {
        let bytes = self.take(want.format)?;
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

    /// The app that copied: the running one the copy names, else the one in front, as macOS does not say.
    fn app(&self) -> Option<AppRef> {
        let source = &self.t.marks.source;
        let named = || Some(text(&self.board.data(source)?.to_vec())?.trim().to_owned());
        let named = self.held.contains(source).then(named).flatten();
        named
            .and_then(|id| front::running(&id))
            .or_else(front::app_ref)
    }
}
