//! The pointer hook on Linux (ADR-0100): it grabs each mouse, speaks through copies on its own thread under a guard,
//! and asks for the one-time setup when the system will not let it open a mouse or make a copy yet.

use super::desk::LinDesk;
use super::guard::{Beat, guard};
use super::host::{Host, refusal};
use super::run::{Ends, work};
use super::stats::Stats;
use super::{TABLE, Table, edges, rule};
use crate::keycodes::KEYCODES;
use kx_module_api::Clock;
use kx_module_api::ports::{
    HookConfig, HookError, HookRun, HookStats, PointerEngine, PointerHook, Scan,
};
use rustix::event::{EventfdFlags, eventfd};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use rustix::io::{Errno, write};
use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// The Linux pointer hook: one run at a time, and one setup window at a time.
pub struct LinuxPointerHook {
    clock: Arc<dyn Clock>,
    busy: Arc<AtomicBool>,
    asking: Arc<AtomicBool>,
}

impl LinuxPointerHook {
    /// A hook whose engine reads time from `clock`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            busy: Arc::default(),
            asking: Arc::default(),
        }
    }
}

impl PointerHook for LinuxPointerHook {
    fn start(
        &self,
        engine: Box<dyn PointerEngine>,
        _config: HookConfig,
    ) -> Result<Box<dyn HookRun>, HookError> {
        let t = TABLE
            .as_ref()
            .ok_or(HookError::Refused(Errno::INVAL.raw_os_error()))?;
        if self.busy.swap(true, Ordering::AcqRel) {
            return Err(HookError::Busy);
        }
        let run = begin(t, &self.clock, &self.busy, engine);
        if run.is_err() {
            self.busy.store(false, Ordering::Release);
        }
        run
    }

    fn setup(&self) {
        if let Some(t) = TABLE.as_ref() {
            rule::ask(&t.setup, &self.asking);
        }
    }
}

/// Takes the mice and starts the thread and its guard; what may wait on the X server comes before the mice are held.
fn begin(
    t: &'static Table,
    clock: &Arc<dyn Clock>,
    busy: &Arc<AtomicBool>,
    engine: Box<dyn PointerEngine>,
) -> Result<Box<dyn HookRun>, HookError> {
    let refused = |e: Errno| HookError::Refused(e.raw_os_error());
    let wake =
        Arc::new(eventfd(0, EventfdFlags::CLOEXEC | EventfdFlags::NONBLOCK).map_err(refused)?);
    let beat = Arc::new(Beat::default());
    let mut desk = LinDesk::new(t, Arc::clone(clock));
    desk.refresh();
    let at = desk.pointer_at();
    let met = desk.scan(&beat);
    if desk.mice.is_empty() {
        return Err(refusal(t, met.denied, rule::needed(&t.setup)));
    }
    let stats = Arc::new(Stats::default());
    let host = Host::new(desk, t, evdev, engine, at, Arc::clone(&stats));
    let stop = Arc::new(AtomicBool::new(false));
    let ends = Ends {
        wake: Arc::clone(&wake),
        folder: folder(t),
        stop: Arc::clone(&stop),
        beat: Arc::clone(&beat),
    };
    let ended = Mutex::new(launch(t, host, ends, Arc::clone(busy), clock)?);
    let wait = Duration::from_millis(t.hook.stop_ms);
    Ok(Box::new(LinuxRun {
        wake,
        stop,
        stats,
        ended,
        wait,
    }))
}

/// Starts the hook's thread over `host` and its guard; the receiver hears the thread end, with the hook free by then.
fn launch(
    t: &'static Table,
    host: Host<LinDesk>,
    ends: Ends,
    busy: Arc<AtomicBool>,
    clock: &Arc<dyn Clock>,
) -> Result<Receiver<()>, HookError> {
    let (done, ended) = channel::<()>();
    let (guarded, watched) = channel::<()>();
    let beat = Arc::clone(&ends.beat);
    let body = move || edges::run(&busy, (done, guarded), || work(host, &ends));
    thread::Builder::new()
        .name(t.hook.thread.clone())
        .spawn(body)
        .map_err(|_| HookError::Thread)?;
    if let Err(e) = guard(t, Arc::clone(clock), beat, watched) {
        tracing::warn!(error = %e, "the mouse hook runs without its guard");
    }
    Ok(ended)
}

/// A watch on the device folder for mice plugged in later; none when the system refuses one.
fn folder(t: &Table) -> Option<OwnedFd> {
    let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).ok()?;
    inotify::add_watch(
        &fd,
        t.devices.folder.as_str(),
        WatchFlags::CREATE | WatchFlags::ATTRIB,
    )
    .ok()?;
    Some(fd)
}

/// A key's evdev code, from the shipped key table.
fn evdev(scan: Scan) -> Option<u16> {
    KEYCODES.as_ref()?.evdev(scan)
}

/// A running hook; dropping it stops the thread and waits for its let-go, at most the table's while.
struct LinuxRun {
    wake: Arc<OwnedFd>,
    stop: Arc<AtomicBool>,
    stats: Arc<Stats>,
    ended: Mutex<Receiver<()>>,
    wait: Duration,
}

impl HookRun for LinuxRun {
    fn wake(&self) {
        let _ = write(&*self.wake, &1u64.to_ne_bytes());
    }

    fn stats(&self) -> HookStats {
        self.stats.now()
    }
}

impl Drop for LinuxRun {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.wake();
        if let Ok(ended) = self.ended.get_mut() {
            let _ = ended.recv_timeout(self.wait);
        }
    }
}
