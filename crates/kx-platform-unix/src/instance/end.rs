//! Ends a copy stuck after Quit: only the one its ending mark names, running this same program as this user, and never
//! this process. The process is held before it is checked, so a reused id is never hit; then it waits a bounded time for
//! it to go.

use super::peer::Held;
use super::{PID_CAP, Table, ids, parse_pid};
use crate::folder;
use kx_platform::ui::UiError;
use rustix::process::Pid;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::time::Duration;

/// Ends the copy the ending mark in the app's folder `dir` names, then waits `wait` at most for it to go.
///
/// # Errors
/// `NoWindow` when no stuck copy of ours is named or it cannot be held.
pub(super) fn end_stuck(dir: &OwnedFd, table: &Table, wait: Duration) -> Result<(), UiError> {
    let pid = marked(dir, table).ok_or(UiError::NoWindow)?;
    if pid == ids::pid() {
        return Err(UiError::NoWindow);
    }
    let raw = i32::try_from(pid).ok().and_then(Pid::from_raw);
    let process = raw.and_then(Held::of).ok_or(UiError::NoWindow)?;
    let still = marked(dir, table) == Some(pid);
    if !(still && process.ours(&table.proc)) {
        return Err(UiError::NoWindow);
    }
    process.end(wait);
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
