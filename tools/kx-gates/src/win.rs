//! Window helpers: list, describe, query, bring to front and close; plus polling until something happens.
#![cfg(windows)]

use std::collections::HashSet;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOT, GUITHREADINFO, GetAncestor, GetClassNameW, GetGUIThreadInfo,
    GetWindowRect, GetWindowThreadProcessId, IsChild, IsIconic, IsWindowVisible, PostMessageW,
    SW_RESTORE, SetForegroundWindow, ShowWindow, WM_CLOSE, WindowFromPoint,
};
use windows::core::{BOOL, PWSTR};

use crate::config::{Keys, Timing};

/// Longest window class we read.
const TEXT_CAP: usize = 512;
/// Longest program path we read: the Windows long-path limit.
const PATH_CAP: u32 = 32_768;

/// `size_of::<T>()` as the `u32` that Win32 structs and calls take.
#[allow(
    clippy::cast_possible_truncation,
    reason = "Win32 structs are far smaller than 4 GiB."
)]
pub const fn size32<T>() -> u32 {
    size_of::<T>() as u32
}

/// Sleeps `ms` milliseconds.
pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Milliseconds since `t`.
pub fn ms_since(t: Instant) -> u64 {
    u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Calls `f` every `poll_ms` until it gives a value or `timeout_ms` has passed.
pub fn poll_until<T>(timeout_ms: u64, poll_ms: u64, mut f: impl FnMut() -> Option<T>) -> Option<T> {
    let end = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if let Some(v) = f() {
            return Some(v);
        }
        if Instant::now() >= end {
            return None;
        }
        sleep_ms(poll_ms);
    }
}

/// A window handle as a plain number, for sets.
pub fn key(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

/// Every top-level window, shown or hidden, topmost first.
#[allow(unsafe_code, reason = "`found` is the `Vec` alive for the call.")]
pub fn all_windows() -> Vec<HWND> {
    unsafe extern "system" fn collect(hwnd: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` is the `Vec` passed below, alive for the whole call.
        unsafe { (*(found.0 as *mut Vec<HWND>)).push(hwnd) };
        BOOL(1)
    }
    let mut found: Vec<HWND> = Vec::new();
    // SAFETY: the callback only touches `found`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM((&raw mut found) as isize)) };
    found
}

/// Every visible top-level window, topmost first.
#[allow(unsafe_code, reason = "A plain query per window.")]
pub fn top_windows() -> Vec<HWND> {
    // SAFETY: a plain query; any handle value is allowed.
    let shown = |w: &HWND| unsafe { IsWindowVisible(*w) }.as_bool();
    all_windows().into_iter().filter(shown).collect()
}

/// True when the compositor hides `hwnd` though it counts as visible, like a closed system panel.
#[allow(unsafe_code, reason = "`v` is a local of the needed size.")]
pub fn cloaked(hwnd: HWND) -> bool {
    let mut v = 0u32;
    // SAFETY: `v` is a local of the size the attribute needs.
    let got =
        unsafe { DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut v).cast(), size32::<u32>()) };
    got.is_ok() && v != 0
}

/// Top-level windows a person can see now: visible and not cloaked.
pub fn seen_windows() -> Vec<HWND> {
    top_windows().into_iter().filter(|&w| !cloaked(w)).collect()
}

/// The windows that exist now, to spot new ones later.
pub fn snapshot() -> HashSet<isize> {
    top_windows().into_iter().map(key).collect()
}

pub use kx_platform_windows::window::title;

/// The window class name.
#[allow(unsafe_code, reason = "The buffer is valid for its whole length.")]
pub fn class(hwnd: HWND) -> String {
    let mut buf = [0u16; TEXT_CAP];
    // SAFETY: the buffer is valid for its whole length.
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    let n = usize::try_from(n).unwrap_or_default();
    String::from_utf16_lossy(buf.get(..n).unwrap_or_default())
}

/// `[class] of program`, for reports.
pub fn describe(hwnd: HWND) -> String {
    if hwnd.is_invalid() {
        return "(none)".to_string();
    }
    // No title: it may name the owner's own document or page.
    let program = program_name(hwnd).unwrap_or_default();
    format!("[{}] of {program}", class(hwnd))
}

/// The file name of the program that owns `hwnd`, such as `notepad.exe`.
pub fn program_name(hwnd: HWND) -> Option<String> {
    kx_platform_windows::front::app_of(owner(hwnd).0)
}

/// The process and thread that own `hwnd`.
#[allow(unsafe_code, reason = "Plain query into a local.")]
pub fn owner(hwnd: HWND) -> (u32, u32) {
    let mut pid = 0;
    // SAFETY: plain query into a local.
    let thread = unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    (pid, thread)
}

/// Full path of the program that owns `hwnd`.
#[allow(unsafe_code, reason = "Our process handle, closed before returning.")]
pub fn program(hwnd: HWND) -> Result<String, String> {
    let pid = owner(hwnd).0;
    let mut buf = vec![0u16; PATH_CAP as usize];
    let mut len = PATH_CAP;
    // SAFETY: the process handle is ours and closed before returning; `len` is the buffer length.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .map_err(|e| format!("OpenProcess {pid}: {e}"))?;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        );
        let _ = CloseHandle(process);
        read.map_err(|e| format!("QueryFullProcessImageNameW: {e}"))?;
    }
    buf.truncate(len.min(PATH_CAP) as usize);
    Ok(String::from_utf16_lossy(&buf))
}

#[allow(unsafe_code, reason = "`info` is a local with `cbSize` set.")]
pub(crate) fn thread_info(thread: u32) -> GUITHREADINFO {
    let mut info = GUITHREADINFO {
        cbSize: size32::<GUITHREADINFO>(),
        ..Default::default()
    };
    // SAFETY: `info` is a local with `cbSize` set, as the call requires; failure leaves it zeroed.
    let _ = unsafe { GetGUIThreadInfo(thread, &raw mut info) };
    info
}

/// The caret window of `thread`, or a null handle.
pub fn caret(thread: u32) -> HWND {
    thread_info(thread).hwndCaret
}

/// The window with keyboard focus in the thread that owns `hwnd`, or a null handle.
pub fn focus(hwnd: HWND) -> HWND {
    thread_info(owner(hwnd).1).hwndFocus
}

/// The window under screen point `p`, child windows included, or a null handle.
#[allow(unsafe_code, reason = "Plain query.")]
pub fn under(p: POINT) -> HWND {
    // SAFETY: plain query; any point is allowed.
    unsafe { WindowFromPoint(p) }
}

/// The top-level window under screen point `p`, or a null handle.
#[allow(unsafe_code, reason = "Plain query.")]
pub fn root_at(p: POINT) -> HWND {
    // SAFETY: plain query; a null result is handled by the caller's comparison.
    unsafe { GetAncestor(under(p), GA_ROOT) }
}

/// True if `w` is `parent` itself or one of its child windows.
#[allow(unsafe_code, reason = "Plain query.")]
pub fn contains(parent: HWND, w: HWND) -> bool {
    // SAFETY: plain query; any handle values are allowed.
    w == parent || unsafe { IsChild(parent, w) }.as_bool()
}

/// The other visible top-level windows of `hwnd`'s process, such as notices and dialogs.
pub fn popups(hwnd: HWND) -> Vec<String> {
    let pid = owner(hwnd).0;
    top_windows()
        .into_iter()
        .filter(|&w| w != hwnd && owner(w).0 == pid)
        .map(describe)
        .collect()
}

pub use spike_core::capture::desktop;

/// The screen box of `hwnd`.
#[allow(unsafe_code, reason = "Plain query into a local.")]
pub fn rect(hwnd: HWND) -> Result<RECT, String> {
    let mut r = RECT::default();
    // SAFETY: plain query into a local.
    unsafe { GetWindowRect(hwnd, &raw mut r) }.map_err(|e| format!("GetWindowRect: {e}"))?;
    Ok(r)
}

/// True when boxes `a` and `b` share a pixel.
pub fn meet(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Asks `hwnd` to close.
#[allow(unsafe_code, reason = "Posting to any window handle is allowed.")]
pub fn close(hwnd: HWND) -> Result<(), String> {
    // SAFETY: posting a message to any window handle is allowed; bad handles give an error.
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
        .map_err(|e| format!("WM_CLOSE to {}: {e}", describe(hwnd)))
}

/// A way to bring a window to the front: `front` or `front_back`.
pub type Front = fn(HWND, &Timing, &Keys) -> bool;

/// Brings `hwnd` to the front with the Alt-tap trick; true once it is in front.
pub fn front(hwnd: HWND, t: &Timing, keys: &Keys) -> bool {
    front_by(hwnd, t, || crate::keys::combo(&keys.alt))
}

/// Like `front`, with an Alt tap that still goes out after the mouse guard stopped the gate, for a step that puts
/// things back.
pub fn front_back(hwnd: HWND, t: &Timing, keys: &Keys) -> bool {
    front_by(hwnd, t, || crate::keys::restore_combo(&keys.alt))
}

/// Brings `hwnd` to the front, sending `tap` before each try, as Windows lets a program that just had input do so.
#[allow(unsafe_code, reason = "Plain calls on a window handle.")]
fn front_by(hwnd: HWND, t: &Timing, tap: impl Fn() -> Result<(), String>) -> bool {
    for _ in 0..t.front_tries.max(1) {
        if kx_platform_windows::window::foreground() == hwnd {
            return true;
        }
        // SAFETY: plain calls on a window handle; failures are checked below.
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
        }
        let _ = tap();
        sleep_ms(t.alt_settle_ms);
        // SAFETY: plain call; the result is checked through the foreground below.
        let _ = unsafe { SetForegroundWindow(hwnd) };
        sleep_ms(t.front_wait_ms);
    }
    kx_platform_windows::window::foreground() == hwnd
}

#[cfg(test)]
mod tests;
