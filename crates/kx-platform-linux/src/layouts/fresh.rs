//! A slow answer kept, and read again off the caller's thread after the first time, so a key press never waits on the
//! session bus; also the lock the layouts' pure parts share.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

/// The name of a thread that reads an answer again.
const THREAD: &str = "kx-layouts";

/// Runs a read again somewhere; false when it could not start.
pub(crate) type Spawn = fn(Box<dyn FnOnce() + Send>) -> bool;

/// The last answer of a slow read, and whether a read is under way.
pub(crate) struct Fresh<T> {
    kept: Arc<Mutex<Kept<T>>>,
    spawn: Spawn,
}

/// The answer read last, and whether a read is under way.
struct Kept<T> {
    said: Option<T>,
    busy: bool,
}

impl<T: Clone + Send + 'static> Fresh<T> {
    /// No answer yet, each later read run by `spawn`.
    pub(crate) fn new(spawn: Spawn) -> Self {
        let kept = Kept {
            said: None,
            busy: false,
        };
        Self {
            kept: Arc::new(Mutex::new(kept)),
            spawn,
        }
    }

    /// Takes `said` as the last answer, as after our own change.
    pub(crate) fn set(&self, said: T) {
        lock(&self.kept).said = Some(said);
    }

    /// The last answer: `read` runs here the first time; later it runs through the spawner, one at a time, while the
    /// caller takes the answer before it.
    pub(crate) fn get(&self, read: impl FnOnce() -> T + Send + 'static) -> T {
        let mut kept = lock(&self.kept);
        let Some(said) = kept.said.clone() else {
            let said = read();
            kept.said = Some(said.clone());
            return said;
        };
        if kept.busy {
            return said;
        }
        kept.busy = true;
        drop(kept);
        let shared = Arc::clone(&self.kept);
        let job = move || {
            let again = read();
            let mut kept = lock(&shared);
            kept.said = Some(again);
            kept.busy = false;
        };
        if !(self.spawn)(Box::new(job)) {
            lock(&self.kept).busy = false;
        }
        said
    }
}

/// Runs `job` on a thread of its own; false when no thread starts.
pub(crate) fn thread(job: Box<dyn FnOnce() + Send>) -> bool {
    thread::Builder::new()
        .name(THREAD.into())
        .spawn(job)
        .is_ok()
}

/// `m` locked; a lock a panic left behind still holds plain data, so it is taken as it is.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
