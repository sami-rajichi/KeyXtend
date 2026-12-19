//! A started worker's process. One thread waits for its end and keeps its exit code; a process is reaped under a lock
//! only, so a stop never reaches another process that took its number.

#[cfg(target_os = "linux")]
use super::table::{Proc, SHIPPED, number};
use kx_platform::worker::{Child, SpawnError};
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, WaitOptions, WaitStatus};
use rustix::process::{kill_process, waitid, waitpid};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// The waiting thread's name.
const THREAD: &str = "kx-worker-end";
/// What a process a signal ended exits as, plus the signal's number, as shells say it.
const SIGNALLED: i32 = 128;
/// The KiB in a MB.
#[cfg(target_os = "linux")]
const KIB_IN_MB: u64 = 1024;

/// The worker's process; dropping it ends the process.
pub struct UnixChild {
    pid: Pid,
    /// True once the process was reaped, so its number may be another's.
    reaped: Arc<Mutex<bool>>,
    ended: Receiver<u32>,
    code: Option<u32>,
}

impl UnixChild {
    /// Takes over our child `pid` once `check` passes it; until then nothing reaps it, so its number stays its own.
    ///
    /// # Errors
    /// The check's own, or `Thread` when the waiting thread does not start; the process is then ended.
    pub(super) fn new(
        pid: Pid,
        check: impl FnOnce() -> Result<(), SpawnError>,
    ) -> Result<Self, SpawnError> {
        let (tell, ended) = mpsc::channel();
        let reaped = Arc::new(Mutex::new(false));
        let gone = Arc::clone(&reaped);
        let wait = move || {
            let _ = tell.send(reap(pid, &gone));
        };
        let waits = || {
            let thread = thread::Builder::new().name(THREAD.to_owned());
            thread.spawn(wait).map_err(|_| SpawnError::Thread)
        };
        if let Err(why) = check().and_then(|()| waits()) {
            stop(pid);
            let _ = waitpid(Some(pid), WaitOptions::empty());
            return Err(why);
        }
        Ok(Self {
            pid,
            reaped,
            ended,
            code: None,
        })
    }
}

/// True when Linux says our child `pid` can gain no right it was not started with.
#[cfg(target_os = "linux")]
pub(super) fn reduced(pid: Pid) -> bool {
    told(pid, |p| &p.reduced) == Some(1)
}

/// The number the line `name` picks holds in the status of our child `pid`.
#[cfg(target_os = "linux")]
fn told(pid: Pid, name: impl Fn(&Proc) -> &str) -> Option<u64> {
    let p = &SHIPPED.as_ref()?.proc;
    let folder = Path::new(&p.root).join(pid.as_raw_nonzero().to_string());
    let text = std::fs::read_to_string(folder.join(&p.status)).ok()?;
    number(&text, name(p))
}

/// Waits for our child `pid` to end, reaps it and gives its exit code.
fn reap(pid: Pid, reaped: &Mutex<bool>) -> u32 {
    let ended = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT;
    while let Err(rustix::io::Errno::INTR) = waitid(WaitId::Pid(pid), ended) {}
    let mut reaped = reaped.lock().unwrap_or_else(PoisonError::into_inner);
    let status = waitpid(Some(pid), WaitOptions::empty());
    *reaped = true;
    let status = status.ok().flatten().map(|(_, status)| status);
    let signal = || Some(SIGNALLED + status?.terminating_signal()?);
    let code = status.and_then(WaitStatus::exit_status).or_else(signal);
    code.and_then(|c| u32::try_from(c).ok()).unwrap_or(u32::MAX)
}

/// Ends process `pid` now.
fn stop(pid: Pid) {
    if let Err(error) = kill_process(pid, Signal::KILL) {
        tracing::warn!(%error, "a worker could not be ended");
    }
}

impl Child for UnixChild {
    fn end(&mut self) {
        let reaped = self.reaped.lock().unwrap_or_else(PoisonError::into_inner);
        if !*reaped {
            stop(self.pid);
        }
    }

    fn code(&mut self, within: Duration) -> Option<u32> {
        if self.code.is_none() {
            self.code = self.ended.recv_timeout(within).ok();
        }
        self.code
    }

    #[cfg(target_os = "linux")]
    fn peak_mb(&mut self) -> Option<u32> {
        let reaped = self.reaped.lock().unwrap_or_else(PoisonError::into_inner);
        let kib = (!*reaped).then(|| told(self.pid, |p| &p.peak))??;
        u32::try_from(kib.div_ceil(KIB_IN_MB)).ok()
    }
}

impl Drop for UnixChild {
    fn drop(&mut self) {
        self.end();
    }
}
