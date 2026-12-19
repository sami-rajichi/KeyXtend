//! Paste at once for another module (owner, 2026-11-17, ADR-0048): the history keeps what the clipboard holds, writes
//! the text as ours with the presence markers, asks the keyboard for one paste on a round of its own, answers right
//! after the keyboard does, and puts the clipboard back after `paste_gap_ms`, a PNG alone with its DIB (ADR-0073),
//! unless another app changed it meanwhile. It answers no, writing nothing, while an insert or a lend runs, past the
//! asker's start, or when `previous` refuses, and a deleted entry or a text that left the history goes back as an empty
//! clipboard.

mod dib;

use std::mem;
use std::time::Duration;

use kx_module_api::Mono;
use kx_module_api::ports::{ClipError, ClipPart, PasteAsk, PasteText, Pasted, TextPasted};

use super::Actor;
use super::board::{Back, Held, own};
use super::paste::Paste;
use super::take::wipe;
use crate::entry::text_of;
use dib::Cut;
pub(super) use dib::DibWait;

/// Where a lent paste is; `back` is `None` once another app changed the clipboard.
#[derive(Debug, Default)]
pub(super) enum Lend {
    /// None under way.
    #[default]
    Idle,
    /// The text was written and the keyboard asked to paste it on `round`, for the asker's `asker`.
    Asked {
        round: u32,
        asker: u32,
        back: Option<Back>,
        since: Mono,
    },
    /// The paste was answered, timed out or never written; the clipboard goes back at `until`, or once the DIB it waits
    /// for came or `media_ms` passed.
    Gap { back: Option<Back>, until: Mono },
}

impl Lend {
    /// True when none is under way.
    pub(super) const fn idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    /// Entry `id` left the history: a put-back due to write it whole writes an empty clipboard instead, and its DIB is
    /// no longer waited for.
    pub(super) fn gone(&mut self, id: u64) {
        if let Self::Asked { back, .. } | Self::Gap { back, .. } = self
            && let Some(back) = back.as_mut().filter(|b| b.held == Held::Entry(id))
        {
            wipe(mem::take(&mut back.parts));
            (back.held, back.dib) = (Held::Empty, None);
        }
    }
}

impl Actor {
    /// Pastes `ask`'s text, asked at `at`, unless an insert or a paste is under way, the paste could not start within
    /// the asker's `start_ms`, or `previous` finds nothing it may put back; a put-back waiting only for its DIB first
    /// goes back as its PNG alone. A PNG alone to put back only sends its DIB ask, so the paste never waits for it.
    pub(super) fn lend(&mut self, ask: PasteText, at: Mono) {
        let (asker, start) = (ask.round, Duration::from_millis(ask.start_ms().into()));
        let free = self.in_time(at, start) && matches!(self.paste.state, Paste::Idle);
        if free {
            self.end_dib_wait();
        }
        let Some(mut back) = (free && self.lent.idle())
            .then(|| self.previous())
            .flatten()
        else {
            return self.answer(asker, false);
        };
        let parts = vec![ClipPart::Text(own(ask.text))];
        // The presence markers keep other clipboard tools from the text; it is never written back, so none is lost.
        let wrote = self.ports.writer.write_lent(&parts, self.settings.wait());
        wipe(parts);
        if let Err(error) = wrote {
            self.unlent(error, back);
            return self.answer(asker, false);
        }
        self.board.wrote(Held::Other);
        if !self.in_time(at, start) {
            self.back_soon(back);
            return self.answer(asker, false);
        }
        let (round, since) = (self.paste.next_round(), self.ports.clock.now());
        self.wait_dib(&mut back);
        let back = Some(back);
        self.lent = Lend::Asked {
            round,
            asker,
            back,
            since,
        };
        // The keyboard answers on this thread while it handles this; the answer waits in the inbox, no lock held.
        self.publish(&PasteAsk { round });
    }

    /// The keyboard's answer to the lent paste: the gap is timed, then the asker hears it, as it may act at once, and
    /// the clipboard goes back after the gap, as even a paste not all sent may still be read. False when not the lend's.
    pub(super) fn lend_pasted(&mut self, pasted: Pasted) -> bool {
        let ours = matches!(self.lent, Lend::Asked { round, .. } if round == pasted.round);
        if !ours {
            return false;
        }
        if let Lend::Asked { asker, back, .. } = mem::take(&mut self.lent) {
            let until = self
                .ports
                .clock
                .now()
                .saturating_add(self.settings.paste_gap());
            self.lent = Lend::Gap { back, until };
            self.answer(asker, pasted.ok);
        }
        true
    }

    /// Another app changed the clipboard while a paste is lent: its copy stays, so nothing is put back.
    pub(super) fn lend_moved(&mut self) {
        if let Lend::Asked { back, .. } | Lend::Gap { back, .. } = &mut self.lent
            && let Some(back) = back.take()
        {
            tracing::info!("the clipboard changed during a lent paste, so it is not put back");
            wipe(back.parts);
        }
    }

    /// At `now`: a paste the keyboard never answered answers no and ends its gap at once, and a gap that ended puts
    /// the clipboard back, once its DIB came or `media_ms` passed.
    pub(super) fn lend_tick(&mut self, now: Mono) {
        while self.lend_due().is_some_and(|due| now >= due) {
            match mem::take(&mut self.lent) {
                Lend::Asked { asker, back, .. } => {
                    tracing::warn!("the keyboard did not answer a lent paste in time");
                    self.answer(asker, false);
                    self.lent = Lend::Gap { back, until: now };
                }
                Lend::Gap { back, .. } => self.cut_back(back, Cut::Late),
                Lend::Idle => {}
            }
        }
    }

    /// When the lent paste's timer is due, if one runs: a gap ends no sooner than the DIB it waits for.
    pub(super) fn lend_due(&self) -> Option<Mono> {
        match &self.lent {
            Lend::Asked { since, .. } => Some(since.saturating_add(self.settings.paste_wait())),
            Lend::Gap { back, until } => {
                let dib = back.as_ref().and_then(|b| b.dib).map(|d| d.until);
                Some(dib.map_or(*until, |d| d.max(*until)))
            }
            Lend::Idle => None,
        }
    }

    /// At the stop, the clipboard goes back; an asker still waiting types its text once its own wait ends.
    pub(super) fn lend_quit(&mut self) {
        if let Lend::Asked { back, .. } | Lend::Gap { back, .. } = mem::take(&mut self.lent) {
            self.cut_back(back, Cut::Quit);
        }
    }

    /// The lent text was not written: `Io` came after the clipboard was emptied, so that write's note counts as ours
    /// and `back` goes back; a busy or refused write left the clipboard as it was, so nothing goes back.
    fn unlent(&mut self, error: ClipError, back: Back) {
        tracing::warn!(%error, "a text to paste was not written to the clipboard");
        if error != ClipError::Io {
            return wipe(back.parts);
        }
        self.board.failed();
        self.back_soon(back);
    }

    /// True while a paste asked at `at` may still start.
    fn in_time(&self, at: Mono, start: Duration) -> bool {
        self.ports.clock.now().saturating_since(at) <= start
    }

    /// Writes `back` as ours, if another app left the clipboard alone, or an empty clipboard if its text left the
    /// history meanwhile; a failure is logged, as the text pasted then stays.
    fn put_back(&mut self, back: Option<Back>) {
        let Some(mut back) = back else { return };
        if text_of(&back.parts).is_some_and(|t| self.lost.has(t)) {
            wipe(mem::take(&mut back.parts));
            back.held = Held::Empty;
        }
        match self.ports.writer.write(&back.parts, self.settings.wait()) {
            Ok(()) => self.board.wrote(back.held),
            Err(error) => tracing::warn!(%error, "the clipboard was not put back after a paste"),
        }
        wipe(back.parts);
    }

    /// Tells the asker of round `round` whether its text was pasted.
    fn answer(&self, round: u32, ok: bool) {
        self.publish(&TextPasted { round, ok });
    }
}
