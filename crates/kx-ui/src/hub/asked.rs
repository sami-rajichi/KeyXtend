//! A later copy's command and the answer it waits for, from the thread that carries the command out, and with no key to
//! type on also from the app's thread. A copy that gives none hangs, and that later copy may end it; only while it
//! starts, for a set time, it answers at once.

use super::{Hub, Request, UiSettings, Wake};
use kx_module_api::{Clock, Mono};
use kx_platform::ui::{Answer, Asked, Command};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// A copy's start, in whose set time silence is only a slow start, never a hang.
pub struct Starting {
    clock: Arc<dyn Clock>,
    since: Mono,
    limit: Duration,
}

impl Starting {
    /// A start that begins now on `clock`, for the time `settings` give (`[ui] start_wait_ms`).
    #[must_use]
    pub fn of(clock: Arc<dyn Clock>, settings: &UiSettings) -> Self {
        Self {
            since: clock.now(),
            clock,
            limit: Duration::from_millis(settings.start_wait_ms),
        }
    }

    /// True while its set time runs.
    #[must_use]
    pub fn runs(&self) -> bool {
        self.clock.now().saturating_since(self.since) < self.limit
    }
}

/// The answers later copies wait for.
#[derive(Default)]
pub(super) struct Owed(Mutex<Answers>);

#[derive(Default)]
struct Answers {
    /// The start, once the app handed it over; it begins anew as the windows are made again.
    start: Option<Starting>,
    /// The keyboard or its bubble drew since then, or neither shows, so silence means a hang from now on.
    drew: bool,
    /// Those the Qt thread owes.
    waiting: Vec<Answer>,
    /// Those the app's thread owes, once the Qt thread did its part.
    app: Vec<Answer>,
}

impl Answers {
    /// True while silence is only a slow start.
    fn starts(&self) -> bool {
        !self.drew && self.start.as_ref().is_some_and(Starting::runs)
    }
}

impl Owed {
    fn lock(&self) -> MutexGuard<'_, Answers> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The windows are made again, which is a start with its own set time.
    pub(super) fn again(&self) {
        let mut owed = self.lock();
        owed.drew = false;
        if let Some(start) = owed.start.as_mut() {
            start.since = start.clock.now();
        }
    }
}

impl Hub {
    /// Takes over this copy's `start`, which began as it first heard later copies.
    pub fn starts(&self, start: Starting) {
        self.owed.lock().start = Some(start);
    }

    /// The keyboard or its bubble drew its first frame, or neither shows: the start is over.
    pub fn drew(&self) {
        self.owed.lock().drew = true;
    }

    /// A later copy's command, as `command` hears it. While this copy starts it is answered at once; then the Qt thread
    /// answers Show and Settings once it did them, and the app's thread Quit, as it stops hearing later copies.
    pub fn asked(&self, asked: Asked) {
        let Asked { command, answer } = asked;
        self.command(command);
        let mut owed = self.owed.lock();
        if owed.starts() {
            drop(owed);
            answer.give();
        } else if command != Command::Quit {
            owed.waiting.push(answer);
            drop(owed);
            self.wake_or_wait(Wake::Asked);
        }
    }

    /// The Qt thread's turn, after `Wake::Asked` or once its loop runs: it carried out what came before, so each later
    /// copy that waits gets its answer. With no keyboard to type on, as while the app's thread starts its module again,
    /// or after Quit, the app's thread must show that it works too.
    pub fn caught_up(&self) {
        let types = {
            let live = self.lock();
            live.face.is_some() && live.requests.is_some()
        };
        let mut owed = self.owed.lock();
        let waiting = std::mem::take(&mut owed.waiting);
        if types {
            drop(owed);
            waiting.into_iter().for_each(Answer::give);
        } else if !waiting.is_empty() {
            owed.app.extend(waiting);
            drop(owed);
            // After Quit nothing is asked any more: the end answers, or its absence does.
            let _ = self.ask(Request::Alive);
        }
    }

    /// The app's thread took `Request::Alive`, so it works: each later copy that waits for it gets its answer.
    pub fn alive(&self) {
        let app = std::mem::take(&mut self.owed.lock().app);
        app.into_iter().for_each(Answer::give);
    }
}
