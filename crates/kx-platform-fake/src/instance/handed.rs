//! A command handed to the fake running copy, as the later copy sees it, and the end of a copy.

use super::{Session, Shared, deaf};
use crate::lock;
use kx_platform::ui::{Handed, Reply, UiError};
use std::sync::{Arc, MutexGuard};
use std::time::Duration;

/// A command handed over: its ticket, and the claim it went to.
pub(super) struct FakeHanded {
    pub(super) shared: Arc<Shared>,
    pub(super) holder: Option<u64>,
    pub(super) ticket: u64,
}

impl Handed for FakeHanded {
    fn reply(&mut self) -> Reply {
        let session = lock(&self.shared.session);
        if session.bent.older || session.answered.contains(&self.ticket) {
            Reply::Taken
        } else if session.holder == self.holder && session.listening {
            Reply::Waiting
        } else {
            Reply::Gone
        }
    }

    /// Ends the copy the command went to, listening or not; it never waits.
    fn end(&self, _wait: Duration) -> Result<(), UiError> {
        let session = lock(&self.shared.session);
        if session.holder != self.holder {
            return Err(UiError::NoWindow);
        }
        end(session)
    }
}

/// Ends the holder in `session` and frees it at once, unless a test bent that.
pub(super) fn end(mut session: MutexGuard<'_, Session>) -> Result<(), UiError> {
    if session.bent.end_refused {
        return Err(UiError::NoWindow);
    }
    session.ends += 1;
    if !session.bent.end_lingers {
        session.holder = None;
        session.ending = false;
        let gone = deaf(&mut session);
        drop(session);
        drop(gone);
    }
    Ok(())
}
