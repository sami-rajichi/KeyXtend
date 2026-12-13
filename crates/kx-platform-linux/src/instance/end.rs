//! Ends a copy stuck after Quit: only the one its ending mark names, running this same program as this user, and never
//! this process. A pidfd holds that process, so a reused id is never hit; then it waits a bounded time for it to go.

use super::{PID_CAP, Paths, Table, folder, ids, parse_pid};
use kx_platform::ui::UiError;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use std::fs;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::Duration;

/// Ends the copy the ending mark in the app's folder `dir` names, then waits `wait` at most for it to go.
///
/// # Errors
/// `NoWindow` when no stuck copy of ours is named or it cannot be held.
pub(super) fn end_stuck(
    dir: &OwnedFd,
    paths: &Paths,
    table: &Table,
    wait: Duration,
) -> Result<(), UiError> {
    let pid = marked(dir, table).ok_or(UiError::NoWindow)?;
    if pid == ids::pid() {
        return Err(UiError::NoWindow);
    }
    let raw = i32::try_from(pid).ok().and_then(Pid::from_raw);
    let held = raw.and_then(|p| pidfd_open(p, PidfdFlags::empty()).ok());
    let process = held.ok_or(UiError::NoWindow)?;
    let still = marked(dir, table) == Some(pid);
    if !(still && ours(paths, table, pid)) {
        return Err(UiError::NoWindow);
    }
    // A refusal means it is going already.
    let _ = pidfd_send_signal(&process, Signal::KILL);
    let mut fds = [PollFd::new(&process, PollFlags::IN)];
    // A copy still going after the wait ends alone.
    let _ = poll(&mut fds, Some(&timespec(wait)));
    Ok(())
}

/// The process id the ending mark in `dir` holds, never read through a link.
fn marked(dir: &OwnedFd, table: &Table) -> Option<u32> {
    let mut text = String::new();
    folder::read(dir, &table.ending)
        .ok()?
        .take(PID_CAP)
        .read_to_string(&mut text)
        .ok()?;
    parse_pid(&text)
}

/// True when `pid` runs as this user the same program as this process.
fn ours(paths: &Paths, table: &Table, pid: u32) -> bool {
    let theirs = paths.proc.join(pid.to_string());
    let mine = paths.proc.join(&table.me);
    let same_user = fs::metadata(&theirs).is_ok_and(|m| m.uid() == ids::user().as_raw());
    let program = |dir: &Path| fs::read_link(dir.join(&table.exe)).ok();
    same_user && program(&theirs).is_some_and(|p| program(&mine) == Some(p))
}

/// `wait` as poll's timeout, saturating.
fn timespec(wait: Duration) -> Timespec {
    Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    }
}
