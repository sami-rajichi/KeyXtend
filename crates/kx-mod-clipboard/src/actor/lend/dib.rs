//! The DIB a put-back picture goes with (ADR-0073): a kept PNG alone asks the media worker for it with the ask Insert
//! uses, and the put-back waits for it up to `media_ms` from the ask. A refused, too big or late DIB, or a new ask or
//! Insert while only the DIB is awaited, leaves the PNG alone, and a late or stray answer is dropped.

use std::mem;

use kx_module_api::Mono;
use kx_module_api::ports::PictureError;
use thiserror::Error;

use super::super::Actor;
use super::super::board::Back;
use super::super::paste::{add_made, alone, wants_dib};
use super::Lend;
use crate::media::Made;

/// The DIB ask a put-back's PNG waits for: its number, and when the wait ends.
#[derive(Copy, Clone, Debug)]
pub(in crate::actor) struct DibWait {
    pub(super) n: u32,
    pub(super) until: Mono,
}

/// Why a put-back's DIB wait ended before its DIB came, logged by kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub(super) enum Cut {
    /// `media_ms` passed first.
    #[error("{}", PictureError::Timeout)]
    Late,
    /// A new paste ask or an Insert came first.
    #[error("a new paste or an Insert came first")]
    Next,
    /// The clipboard history stopped first.
    #[error("the clipboard history stopped")]
    Quit,
}

impl Actor {
    /// Puts `back` back once its DIB wait ended by `cut`: a DIB still due leaves its PNG alone, logged by kind.
    pub(super) fn cut_back(&mut self, back: Option<Back>, cut: Cut) {
        if back.as_ref().is_some_and(|b| b.dib.is_some()) {
            alone(&cut);
        }
        self.put_back(back);
    }

    /// Asks the media worker for the DIB of `back`'s PNG when it has none; a stopped worker leaves the PNG alone.
    pub(super) fn wait_dib(&mut self, back: &mut Back) {
        if !wants_dib(&back.parts) {
            return;
        }
        if let Some(n) = self.ask_dib(&back.parts) {
            let until = self.ports.clock.now();
            let until = until.saturating_add(self.settings.media_wait());
            back.dib = Some(DibWait { n, until });
        }
    }

    /// Puts `back` back now, or, for a PNG alone, once its DIB came or `media_ms` passed, as a lend that ran does.
    pub(super) fn back_soon(&mut self, mut back: Back) {
        self.wait_dib(&mut back);
        if back.dib.is_none() {
            return self.put_back(Some(back));
        }
        let until = self.ports.clock.now();
        self.lent = Lend::Gap {
            back: Some(back),
            until,
        };
    }

    /// A gap that ended and waits only for its DIB puts the PNG back alone now, so a new ask or an Insert goes on; that
    /// DIB is dropped when it comes.
    pub(in crate::actor) fn end_dib_wait(&mut self) {
        let now = self.ports.clock.now();
        if matches!(&self.lent, Lend::Gap { until, .. } if now >= *until) {
            let gap = mem::take(&mut self.lent);
            if let Lend::Gap { back, .. } = gap {
                self.cut_back(back, Cut::Next);
            }
        }
    }

    /// Takes `made` when a put-back waits for it, its DIB going right after the PNG within the cap; gives it back
    /// otherwise, for an insert or to drop.
    pub(in crate::actor) fn lend_made(&mut self, made: Made) -> Option<Made> {
        let cap = self.limits.max_entry_bytes;
        let back = match &mut self.lent {
            Lend::Asked { back, .. } | Lend::Gap { back, .. } => back.as_mut(),
            Lend::Idle => None,
        };
        let Some(back) = back.filter(|b| b.dib.is_some_and(|d| d.n == made.n)) else {
            return Some(made);
        };
        back.dib = None;
        add_made(&mut back.parts, made.dib, cap);
        None
    }
}
