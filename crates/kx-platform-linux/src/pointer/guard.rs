//! The guard of the hook's thread (ADR-0100): while the thread works on one batch longer than the table allows, every
//! grabbed mouse goes back to the system, so a stuck hook never holds the pointer. It holds its own handle on each mouse,
//! as a grab belongs to the opened file, not to one handle.

use super::Table;
use super::host::stalled;
use super::ioctl::set;
use crate::x11::lock;
use kx_module_api::{Clock, Mono};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// The thread's beat: since when it works on a batch, whether the guard gave the mice back, and the guard's handles.
#[derive(Default)]
pub(super) struct Beat {
    /// The batch's start in µs plus one, or 0 while the thread waits.
    since: AtomicU64,
    gave_up: AtomicBool,
    handles: Mutex<Vec<(u64, OwnedFd)>>,
}

impl Beat {
    /// The thread began a batch at `now`.
    pub(super) fn busy(&self, now: Mono) {
        self.since
            .store(now.as_us().saturating_add(1), Ordering::Release);
    }

    /// The thread waits again.
    pub(super) fn idle(&self) {
        self.since.store(0, Ordering::Release);
    }

    /// True once the guard gave the mice back; the run then ends.
    pub(super) fn gave_up(&self) -> bool {
        self.gave_up.load(Ordering::Acquire)
    }

    /// Keeps a handle on mouse `id`, opened as `fd`.
    pub(super) fn keep(&self, id: u64, fd: &OwnedFd) {
        match rustix::io::fcntl_dupfd_cloexec(fd, 0) {
            Ok(handle) => lock(&self.handles).push((id, handle)),
            Err(e) => tracing::warn!(error = %e, "the mouse guard holds no handle on a mouse"),
        }
    }

    /// Drops the handle on mouse `id`, which went.
    pub(super) fn forget(&self, id: u64) {
        lock(&self.handles).retain(|(kept, _)| *kept != id);
    }

    /// The batch began before `limit_us` ago: the mice go back to the system.
    fn check(&self, t: &Table, now: Mono, limit_us: u64) -> bool {
        let since = self.since.load(Ordering::Acquire);
        let stuck = stalled(since, now.as_us(), limit_us);
        if stuck {
            self.gave_up.store(true, Ordering::Release);
            for (_, fd) in lock(&self.handles).iter() {
                let _ = set(fd.as_fd(), (t.evioc.group, t.evioc.grab), 0);
            }
            tracing::warn!("the mouse hook stalled, so every mouse went back to the system");
        }
        stuck
    }
}

/// Starts the guard over `beat`; it ends when the run drops `ended`'s sender, or once it gave the mice back.
///
/// # Errors
/// The thread did not start.
pub(super) fn guard(
    t: &'static Table,
    clock: Arc<dyn Clock>,
    beat: Arc<Beat>,
    ended: Receiver<()>,
) -> std::io::Result<()> {
    let every = Duration::from_millis(t.hook.watch_ms);
    let limit_us = Duration::from_millis(t.hook.stuck_ms).as_micros();
    let limit_us = u64::try_from(limit_us).unwrap_or(u64::MAX);
    let body = move || {
        while let Err(RecvTimeoutError::Timeout) = ended.recv_timeout(every) {
            if beat.check(t, clock.now(), limit_us) {
                return;
            }
        }
    };
    thread::Builder::new()
        .name(t.hook.guard.clone())
        .spawn(body)
        .map(drop)
}
