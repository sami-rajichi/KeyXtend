//! What the hook writes, in order, held back after each press it makes: GTK takes a press that a move follows within a
//! few tens of milliseconds for one made where the move went, so what follows waits `press_gap_ms` (ADR-0100). Pure,
//! so every system tests it.

use super::frame::Raw;
use kx_module_api::Mono;
use std::collections::VecDeque;
use std::time::Duration;

/// One write: a copy's id, its events, and whether it presses a button for the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Out {
    pub dev: u64,
    pub raws: Vec<Raw>,
    pub press: bool,
}

/// The writes still owed, and the end of the gap after the last press that went.
#[derive(Debug)]
pub(super) struct Later {
    gap: Duration,
    until: Option<Mono>,
    owed: VecDeque<Out>,
}

impl Later {
    /// Nothing owed, with `gap` after each press.
    pub(super) const fn new(gap: Duration) -> Self {
        Self {
            gap,
            until: None,
            owed: VecDeque::new(),
        }
    }

    /// Owes `out` behind every write owed before it; an empty one is dropped.
    pub(super) fn put(&mut self, out: Out) {
        if !out.raws.is_empty() {
            self.owed.push_back(out);
        }
    }

    /// The writes that may go at `now`, in order: none inside a gap, and none past a press, whose own gap then starts.
    pub(super) fn take(&mut self, now: Mono) -> Vec<Out> {
        let mut go = Vec::new();
        if self.until.is_some_and(|until| now < until) {
            return go;
        }
        self.until = None;
        while let Some(out) = self.owed.pop_front() {
            let press = out.press;
            go.push(out);
            if press {
                self.until = Some(now.saturating_add(self.gap));
                break;
            }
        }
        go
    }

    /// Every write owed, gap or not, as the hook stops.
    pub(super) fn all(&mut self) -> Vec<Out> {
        self.until = None;
        self.owed.drain(..).collect()
    }

    /// When the next write owed may go; `None` with none owed.
    pub(super) fn due(&self) -> Option<Mono> {
        (!self.owed.is_empty()).then(|| self.until.unwrap_or_default())
    }
}
