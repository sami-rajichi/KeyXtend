//! The caret's moves (ADR-0094): one that no key of ours explains is a click or another keyboard's key, so the box is
//! read again once the caret rests.

use super::Actor;
use crate::pack::Pack;
use kx_module_api::Mono;
use std::time::Duration;

/// What is known of the moves of the box's caret.
pub(super) struct Caret {
    /// How long the app may take to show a key of ours, and how long the caret rests before the box is read.
    rest: Duration,
    /// When the keyboard typed the last piece the tracker followed by itself.
    typed: Option<Mono>,
    /// When the box is read again.
    due: Option<Mono>,
}

impl Caret {
    /// A caret that has not moved yet and rests after `rest`.
    pub(super) fn new(rest: Duration) -> Self {
        Self {
            rest,
            typed: None,
            due: None,
        }
    }

    /// The tracker followed a piece `at` this time, which explains the moves before it and those that come right after.
    pub(super) fn explained(&mut self, at: Mono) {
        self.typed = Some(at);
        self.due = None;
    }

    /// The tracker lost its place, so the next move tells where it is.
    pub(super) fn lost(&mut self) {
        self.typed = None;
    }

    /// The caret moved at `now`.
    fn moved(&mut self, now: Mono) {
        let ours = |at: Mono| now.saturating_since(at) < self.rest;
        if !self.typed.is_some_and(ours) {
            self.due = Some(now.saturating_add(self.rest));
        }
    }

    /// How long from `now` until the caret has rested; `None` when no move waits.
    pub(super) fn next(&self, now: Mono) -> Option<Duration> {
        self.due.map(|due| due.saturating_since(now))
    }

    /// True once, when the caret has rested by `now` after a move.
    fn rested(&mut self, now: Mono) -> bool {
        self.due.take_if(|due| *due <= now).is_some()
    }
}

impl Actor {
    /// The caret of the app's box moved; behind a panel's line it counts for nothing.
    pub(super) fn caret_moved(&mut self) {
        if self.line.is_app() {
            self.caret.moved(self.ports.clock.now());
        }
    }

    /// Reads the box again, as after a click, when its caret moved and has rested since; true when the lane changes.
    pub(super) fn caret_rested(&mut self, seed: Option<&Pack<'_>>) -> bool {
        let rested = self.caret.rested(self.ports.clock.now());
        rested && self.line.is_app() && self.following() && self.clicked(seed)
    }
}
