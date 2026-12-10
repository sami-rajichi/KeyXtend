//! Which copy stuck after Quit to end: the first process behind an ending window that is a copy of ours and still shows
//! that window once opened. Pure over the `Os` seam, so it is tested everywhere; the Windows calls are in `win::end`.

use std::time::Duration;

use kx_platform::ui::UiError;

/// What the end needs from the OS, so its aim is tested without it.
pub(super) trait Os {
    /// An ending window.
    type Window: Copy;
    /// An open process that may be ended.
    type Process;
    /// The ending window after `after`, or the first with `None`.
    fn next(&self, after: Option<Self::Window>) -> Option<Self::Window>;
    /// The process that shows `window`, or `None` once it is gone.
    fn owner(&self, window: Self::Window) -> Option<u32>;
    /// Process `pid`, opened with the right to end it and wait for it.
    fn open(&self, pid: u32) -> Option<Self::Process>;
    /// True when `pid` runs this same program in this same session and is not this process.
    fn ours(&self, pid: u32) -> bool;
    /// Ends `process`, then waits `wait` at most for it to go; one still going then ends alone.
    fn end(&self, process: &Self::Process, wait: Duration);
}

/// Walks every ending window `os` shows and ends the first stuck copy of ours, so a fake window cannot hide it.
///
/// # Errors
/// `NoWindow` when no ending window belongs to a stuck copy of ours.
pub(super) fn end_first<O: Os>(os: &O, wait: Duration) -> Result<(), UiError> {
    let mut window = os.next(None);
    while let Some(at) = window {
        if let Some(process) = aim(os, at) {
            os.end(&process, wait);
            return Ok(());
        }
        window = os.next(Some(at));
    }
    Err(UiError::NoWindow)
}

/// The process behind `window`, opened, when it is a stuck copy of ours that still shows `window` once open.
fn aim<O: Os>(os: &O, window: O::Window) -> Option<O::Process> {
    let pid = os.owner(window)?;
    let process = os.open(pid)?;
    let still = os.owner(window) == Some(pid);
    (still && os.ours(pid)).then_some(process)
}

/// True when program paths `a` and `b` name the same file, as Windows compares names without case.
pub(super) fn same_path(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

#[cfg(test)]
mod tests;
