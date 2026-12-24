//! Ends a copy stuck after Quit, whose ending window this desktop shows, or one whose command window never answered:
//! only one running this same program in this same session, and never this process; then it waits a bounded time for it
//! to go.

use std::time::Duration;

use kx_platform::ui::UiError;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess,
    WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, HWND_MESSAGE,
};
use windows::core::PCWSTR;

use super::super::aim::{Os, end_first, end_one, same_path};
use super::Owned;
use crate::front::path_of;

/// The exit code a copy ended this way gets, so its end reads apart from a clean quit's 0.
pub(super) const ENDED_EXIT: u32 = 1;

/// Ends the stuck copy whose ending window has class `class` (UTF-16 with a null), waiting `wait` at most for it to go.
pub(super) fn end_stuck(class: &[u16], wait: Duration) -> Result<(), UiError> {
    end_first(&WinOs { class }, wait)
}

/// Ends the copy whose command window is `window`, waiting `wait` at most for it to go.
pub(super) fn end_at(window: HWND, wait: Duration) -> Result<(), UiError> {
    end_one(&WinOs { class: &[] }, window, wait)
}

/// The process that shows `window`, or `None` once it is gone.
#[allow(unsafe_code, reason = "Reads the process id behind a window.")]
pub(super) fn owner_of(window: HWND) -> Option<u32> {
    let mut pid = 0;
    // SAFETY: a plain query into `pid`, which outlives it; a gone window gives thread 0.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&raw mut pid)) };
    (thread != 0).then_some(pid)
}

/// This desktop's message-only windows of one class, and the processes behind them.
pub(super) struct WinOs<'a> {
    /// The class `next` walks, UTF-16 with a null.
    pub(super) class: &'a [u16],
}

impl Os for WinOs<'_> {
    type Window = HWND;
    type Process = Owned;

    #[allow(unsafe_code, reason = "Finds the next message-only window of a class.")]
    fn next(&self, after: Option<HWND>) -> Option<HWND> {
        let class = PCWSTR(self.class.as_ptr());
        // SAFETY: the class name ends with a null; only message-only windows after `after` are searched.
        unsafe { FindWindowExW(Some(HWND_MESSAGE), after, class, PCWSTR::null()) }.ok()
    }

    fn owner(&self, window: HWND) -> Option<u32> {
        owner_of(window)
    }

    #[allow(unsafe_code, reason = "Opens a process handle that `Owned` closes.")]
    fn open(&self, pid: u32) -> Option<Owned> {
        let access = PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
        // SAFETY: a plain call with numbers; `Owned` closes the handle once.
        unsafe { OpenProcess(access, false, pid) }.ok().map(Owned)
    }

    fn ours(&self, pid: u32) -> bool {
        let me = std::process::id();
        let same_session = session_of(pid).is_some_and(|s| session_of(me) == Some(s));
        let program = path_of(pid).zip(path_of(me));
        pid != me && same_session && program.is_some_and(|(theirs, mine)| same_path(&theirs, &mine))
    }

    #[allow(unsafe_code, reason = "Ends a process we opened and waits on it.")]
    fn end(&self, process: &Owned, wait: Duration) {
        // SAFETY: a live handle we opened with the right to end it, so a refusal means it is exiting already.
        let _ = unsafe { TerminateProcess(process.0, ENDED_EXIT) };
        // INFINITE would never return, so the longest wait is one less.
        let ms = u32::try_from(wait.as_millis()).map_or(INFINITE - 1, |ms| ms.min(INFINITE - 1));
        // SAFETY: waits on a live handle we own, for `ms` at most.
        let _ = unsafe { WaitForSingleObject(process.0, ms) };
    }
}

/// The session process `pid` runs in, or `None` when Windows will not say.
#[allow(unsafe_code, reason = "Reads a process's session id into a local.")]
fn session_of(pid: u32) -> Option<u32> {
    let mut id = 0;
    // SAFETY: `id` outlives the call, which writes one number.
    let read = unsafe { ProcessIdToSessionId(pid, &raw mut id) };
    read.ok().map(|()| id)
}
