//! One scripted worker's own pipe, as each real worker is a process of its own: its notes, its exit and the ask that
//! waits for its reply. An old worker's goodbye then closes only its own pipe.

use super::{Faked, Frame};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One worker's pipe, shared by the script and that worker.
pub(super) struct Pipe<F: Faked>(Arc<Mutex<Ends<F>>>);

/// What one worker's pipe holds.
pub(super) struct Ends<F: Faked> {
    /// The worker's notes, once a stream took them; dropping it closes them.
    pub(super) tap: Option<Sender<Frame<F>>>,
    /// How the worker quit, if it did; a worker that quit reads as closed.
    pub(super) exit: Option<u32>,
    /// The id of the ask that waits for its reply.
    pub(super) asked: Option<u32>,
}

impl<F: Faked> Default for Pipe<F> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Ends {
            tap: None,
            exit: None,
            asked: None,
        })))
    }
}

impl<F: Faked> Clone for Pipe<F> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<F: Faked> Pipe<F> {
    /// The pipe's ends, held.
    pub(super) fn ends(&self) -> MutexGuard<'_, Ends<F>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The worker quits with `code`, and its notes close.
    pub(super) fn quit(&self, code: u32) {
        let mut ends = self.ends();
        ends.exit = Some(code);
        ends.tap = None;
    }
}
