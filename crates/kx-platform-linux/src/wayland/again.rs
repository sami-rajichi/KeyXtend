//! When the Wayland thread asks the portal again (P15, ADR-0093): a locked screen, the desktop's own stop button or a slow
//! start ends its link, and it then rests until a key or a scroll wants one, so no dialog ever comes unasked.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// What the thread does now.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum State {
    /// It asks the portal, or follows its devices.
    #[default]
    Busy,
    /// Its link ended, and nothing wanted another since.
    Resting,
    /// The last handle went.
    Ended,
}

/// Where the thread rests, and a key wakes it.
#[derive(Debug, Default)]
pub(crate) struct Again {
    state: Mutex<State>,
    changed: Condvar,
}

impl Again {
    /// Rests until a device is wanted; false once the last handle went.
    pub(crate) fn rest(&self) -> bool {
        let mut now = self.now();
        if *now == State::Busy {
            *now = State::Resting;
        }
        self.changed.notify_all();
        let woken = self.changed.wait_while(now, |s| *s == State::Resting);
        *woken.unwrap_or_else(PoisonError::into_inner) == State::Busy
    }

    /// Ends every rest, as the last handle went.
    pub(crate) fn end(&self) {
        *self.now() = State::Ended;
        self.changed.notify_all();
    }

    /// Tells a key that waits to look at its device again.
    pub(crate) fn told(&self) {
        drop(self.now());
        self.changed.notify_all();
    }

    /// Wakes a resting thread and waits until its device is `ready`, `wait` at most. A thread that asks already is left
    /// alone, so keys typed beside the system's dialog never pile up.
    pub(crate) fn want(&self, ready: impl Fn() -> bool, wait: Duration) {
        let mut now = self.now();
        if *now != State::Resting || ready() {
            return;
        }
        *now = State::Busy;
        self.changed.notify_all();
        let asks = |s: &mut State| *s == State::Busy && !ready();
        drop(self.changed.wait_timeout_while(now, wait, asks));
    }

    /// The state, locked; one a panic left behind still holds plain data, so it is taken as it is.
    fn now(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;
