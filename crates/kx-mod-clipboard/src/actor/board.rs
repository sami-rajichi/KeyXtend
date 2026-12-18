//! What the clipboard holds, as the watch and our own writes told it, so Paste at once puts an entry back whole but
//! never a skipped app's or a foreign marked copy (owner, 2026-11-17, ADR-0048), nor one that left the history or a
//! take read, for which it leaves the clipboard empty (owner's check, 2026-11-21); our own hidden copy comes back
//! (ADR-0073). A copy made before the start is unknown, our writes' echoes keep the board, and a presence marker is
//! checked live at the read.

use std::mem;

use kx_module_api::ports::{ClipError, ClipNote, ClipPart};
use kx_module_api::{Redacted, Secret};

use super::Actor;
use super::lend::DibWait;
use super::take::wipe;
use crate::entry::text_of;

/// What the clipboard holds, as far as the history knows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Held {
    /// Anything the history cannot name; its unmarked text alone may come back.
    #[default]
    Other,
    /// Nothing.
    Empty,
    /// Entry `id`'s content.
    Entry(u64),
    /// The content of an entry the history deleted, or a copy a take read; it never goes back.
    Gone,
}

/// What the clipboard holds, how many of our writes the watch has not told back yet, whether it may hold a skipped
/// app's or a marked copy, and whether our last write failed after it emptied the clipboard.
#[derive(Debug, Default)]
pub(super) struct Board {
    held: Held,
    echoes: u32,
    skipped: bool,
    failed: bool,
}

impl Board {
    /// The watch told `note`, from a skipped app or unread when `skipped`; true for our own write's echo, which keeps
    /// the board, while any other note drops the echoes still due. A foreign mark holds like a skipped app's note, as
    /// number markers alone may mark a password, until another app's copy, a clear or our own write; our own hidden
    /// copy that is no echo, such as voice's Copy, holds `Other`, whose text may come back (ADR-0073).
    pub(super) fn heard(&mut self, note: &ClipNote, skipped: bool) -> bool {
        let cleared = matches!(note, ClipNote::Cleared { .. });
        let marked = matches!(note, ClipNote::Marked { .. });
        let ours = matches!(note, ClipNote::Ours);
        if mem::take(&mut self.failed) && (ours || cleared) && !skipped {
            return true;
        }
        if (marked || ours) && self.echoes > 0 && !skipped {
            self.echoes -= 1;
            return true;
        }
        self.echoes = 0;
        self.skipped = (skipped || marked) && !cleared;
        self.held = if cleared { Held::Empty } else { Held::Other };
        false
    }

    /// The copy just told was kept as entry `id`.
    pub(super) fn kept(&mut self, id: u64) {
        self.held = Held::Entry(id);
    }

    /// Entry `id` left the history, so its content never goes back if the board holds it.
    pub(super) fn gone(&mut self, id: u64) {
        if self.held == Held::Entry(id) {
            self.held = Held::Gone;
        }
    }

    /// The copy just told is one a take read, so it never goes back.
    pub(super) fn taken(&mut self) {
        self.held = Held::Gone;
    }

    /// We wrote what `held` names, so its echo is due and no skipped app's copy is left.
    pub(super) fn wrote(&mut self, held: Held) {
        (self.held, self.skipped) = (held, false);
        self.echoes = self.echoes.saturating_add(1);
    }

    /// Our write failed with `Io`, after it emptied the clipboard, so its note is sure to come, ours or a clear; the
    /// next such note is our echo once, apart from the echoes counted, and any other next note ends that (ADR-0073).
    pub(super) const fn failed(&mut self) {
        self.failed = true;
    }
}

/// What to write back after a paste, what the board then holds, and the DIB its PNG alone still waits for.
#[derive(Debug)]
pub(super) struct Back {
    pub(super) parts: Vec<ClipPart>,
    pub(super) held: Held,
    pub(super) dib: Option<DibWait>,
}

impl Back {
    /// `parts` to write back, the board then holding `held`, with no DIB asked yet.
    const fn new(parts: Vec<ClipPart>, held: Held) -> Self {
        Self {
            parts,
            held,
            dib: None,
        }
    }
}

/// What a kept entry on the board gives back.
enum Found {
    /// All its stored parts; a PNG alone gets its DIB from the lend.
    Whole(Vec<ClipPart>),
    /// The clipboard's text differs, so the entry is no longer there.
    Moved,
    /// The store cannot read it, so nothing goes back.
    Partial,
}

impl Actor {
    /// What to put back after a paste: the entry on the board, whole; else the clipboard's unmarked text alone; or
    /// nothing for an empty clipboard or a text that left the history or a take read. `None` for a skipped app's or a
    /// foreign marked copy, an unreadable clipboard, an entry the store cannot read, or no text the history can name, as
    /// it may be a picture unless the system says nothing is there.
    pub(super) fn previous(&mut self) -> Option<Back> {
        if self.board.skipped {
            tracing::info!(
                "a skipped app's or a marked copy may be on the clipboard, so the text is typed"
            );
            return None;
        }
        let text = self.unmarked().ok()?;
        let held = self.board.held;
        if let Held::Entry(id) = held {
            match self.whole(id, text.as_ref()) {
                Found::Whole(parts) => return Some(Back::new(parts, held)),
                Found::Partial => {
                    tracing::info!(
                        "the entry on the clipboard cannot come back whole, so the text is typed"
                    );
                    return None;
                }
                Found::Moved => {}
            }
        }
        let gone = held == Held::Gone || text.as_ref().is_some_and(|t| self.lost.has(t.expose()));
        let (parts, held) = match (text, held) {
            // The read text is wiped as it drops, and never written.
            (Some(_), _) if gone => {
                tracing::info!(
                    "a forgotten or taken copy is on the clipboard, so it is emptied after the paste"
                );
                (Vec::new(), Held::Empty)
            }
            (Some(text), _) => (vec![ClipPart::Text(own(text))], Held::Other),
            (None, Held::Empty) => (Vec::new(), held),
            (None, _) if self.ports.clip.empty() => (Vec::new(), Held::Empty),
            (None, _) => return None,
        };
        Some(Back::new(parts, held))
    }

    /// The clipboard's text once the live check finds no private marker on it; a marked, long or unreadable one is
    /// logged, and only a failed read warns.
    fn unmarked(&self) -> Result<Option<Secret>, ClipError> {
        let (wait, cap) = (self.settings.wait(), self.settings.back_chars);
        let read = self.ports.clip.unmarked_text(wait, cap);
        match &read {
            Ok(_) => {}
            Err(ClipError::Marked) => {
                tracing::info!("a private copy is on the clipboard, so the text is typed");
            }
            Err(ClipError::TooLong) => {
                tracing::info!("a text past back_chars is on the clipboard, so the text is typed");
            }
            Err(error) => tracing::warn!(%error, "the clipboard was not read before a paste"),
        }
        read
    }

    /// Entry `id` as the clipboard holds it: whole when the text agrees, or neither has text; moved when the text
    /// differs; partial when the store cannot read it.
    fn whole(&self, id: u64, text: Option<&Secret>) -> Found {
        let stored = self.history.get(id).map(|e| self.store.parts(e));
        let Some(Ok(Some(parts))) = stored else {
            return Found::Partial;
        };
        if text_of(&parts) == text.map(|t| t.expose().as_str()) {
            return Found::Whole(parts);
        }
        wipe(parts);
        Found::Moved
    }
}

/// Moves `text` into a clipboard part, leaving nothing behind to wipe.
pub(super) fn own(text: Secret) -> Redacted<String> {
    let mut text = text.into_inner();
    Redacted::new(mem::take(&mut *text))
}
