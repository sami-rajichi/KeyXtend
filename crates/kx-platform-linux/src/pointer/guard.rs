//! The guard of the hook's thread (ADR-0100): while the thread works on one batch longer than the table allows, every
//! grabbed mouse goes back to the system and every copy goes, with what it held down. It holds its own handles on both, as
//! a grab and a copy belong to the opened file, not to one handle.

use super::Table;
use super::host::stalled;
use super::ioctl::{bare, set};
use crate::x11::lock;
use kx_module_api::{Clock, Mono};
use rustix::io::fcntl_dupfd_cloexec;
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
    handles: Mutex<Vec<Pair>>,
}

/// The guard's handles on the mouse `id` and on its copy.
struct Pair {
    id: u64,
    mouse: OwnedFd,
    copy: Option<OwnedFd>,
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

    /// Keeps handles on mouse `id`, opened as `mouse`, and on its `copy`.
    pub(super) fn keep(&self, id: u64, mouse: &OwnedFd, copy: &OwnedFd) {
        let copy = fcntl_dupfd_cloexec(copy, 0).ok();
        match fcntl_dupfd_cloexec(mouse, 0) {
            Ok(mouse) => lock(&self.handles).push(Pair { id, mouse, copy }),
            Err(e) => tracing::warn!(error = %e, "the mouse guard holds no handle on a mouse"),
        }
    }

    /// Drops the handles on mouse `id`, which went.
    pub(super) fn forget(&self, id: u64) {
        lock(&self.handles).retain(|p| p.id != id);
    }

    /// The batch began before `limit_us` ago: the mice go back to the system, then the copies go.
    fn check(&self, t: &Table, now: Mono, limit_us: u64) -> bool {
        let since = self.since.load(Ordering::Acquire);
        let stuck = stalled(since, now.as_us(), limit_us);
        if stuck {
            self.gave_up.store(true, Ordering::Release);
            let pairs = lock(&self.handles);
            for p in pairs.iter() {
                let _ = set(p.mouse.as_fd(), (t.evioc.group, t.evioc.grab), 0);
            }
            // A copy may be the one the thread is stuck in, so every mouse is back first.
            for copy in pairs.iter().filter_map(|p| p.copy.as_ref()) {
                let _ = bare(copy, (t.uinput.group, t.uinput.destroy));
            }
            drop(pairs);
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
