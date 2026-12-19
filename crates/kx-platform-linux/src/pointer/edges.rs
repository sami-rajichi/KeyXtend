//! The two edges of a run (ADR-0107): a mouse is taken only while nothing on it is down, as the desktop would never
//! hear it come up, and the hook is free again before anyone hears the run end. Pure, so every system tests it.

use std::sync::atomic::{AtomicBool, Ordering};

/// A mouse as the hook takes it.
pub(super) trait Mouse {
    /// Why the system refused.
    type Err;

    /// True while one of its buttons or keys is down; what it queued of them until now is dropped.
    fn down(&self) -> Result<bool, Self::Err>;

    /// Takes it for us alone, or gives it back.
    fn grab(&self, on: bool) -> Result<(), Self::Err>;
}

/// Takes `mouse` while nothing on it is down; false while something is, also when it went down as it was taken.
pub(super) fn take<M: Mouse>(mouse: &M) -> Result<bool, M::Err> {
    if mouse.down()? {
        return Ok(false);
    }
    mouse.grab(true)?;
    if !mouse.down()? {
        return Ok(true);
    }
    mouse.grab(false)?;
    Ok(false)
}

/// Sets its flag false when dropped, so a panic frees the hook too.
struct Free<'a>(&'a AtomicBool);

impl Drop for Free<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Runs `work`, frees `busy`, then drops `ends`, so whoever hears them may start the hook again at once.
pub(super) fn run<E>(busy: &AtomicBool, ends: E, work: impl FnOnce()) {
    {
        let _free = Free(busy);
        work();
    }
    drop(ends);
}
