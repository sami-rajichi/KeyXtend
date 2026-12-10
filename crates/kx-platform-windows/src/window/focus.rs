//! The focus: which window is in front, the last front window that is not ours, and giving the focus back when one of
//! ours took it (ADR-0064).

use kx_platform::ui::FocusToken;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

use super::memo::Memo;
use super::should_give_back;
use super::win::{is_ours, title, top_level, traits};

/// The last front window the user could type in that is not ours, and the last walk that found none. The tray's
/// front-window hook and the layout reader note each front window, so no hook of its own is needed.
static LAST: Memo = Memo::new();

/// `hwnd` as a focus token.
pub(super) fn token_of(hwnd: HWND) -> FocusToken {
    FocusToken::new(u64::try_from(hwnd.0.addr()).unwrap_or_default())
}

/// The window in front now; null when there is none.
#[must_use]
#[allow(unsafe_code, reason = "A plain window query.")]
pub fn foreground() -> HWND {
    // SAFETY: a plain query.
    unsafe { GetForegroundWindow() }
}

/// Notes `hwnd`, a window that came to the front, when it is another app's window the user can type in.
pub fn note(hwnd: HWND) {
    if typable(hwnd) {
        LAST.note(hwnd.0.addr());
    }
}

/// The last front window that is not ours: the one in front, else the noted one, else the next, front first, each only
/// while the user can type in it.
#[must_use]
pub fn last_front() -> Option<HWND> {
    let in_reach = |addr| typable(handle(addr));
    LAST.last(foreground().0.addr(), in_reach, windows)
        .map(handle)
}

/// Gives the focus to the last front window that is not ours, found afresh, while one of ours has it, unless that one
/// is titled `keep`; nothing gets it when no other app's window is in reach, so the system picks.
#[allow(unsafe_code, reason = "A focus change Windows allows us.")]
pub fn give_back(keep: Option<&str>) {
    let front = foreground();
    let kept = keep.is_some_and(|k| title(front) == k);
    if !should_give_back(is_ours(front), kept) {
        return;
    }
    let in_reach = |addr| typable(handle(addr));
    if let Some(to) = LAST.fresh(front.0.addr(), in_reach, windows).map(handle) {
        // SAFETY: one of our windows is in front, so Windows allows the change; `to` is another app's live window.
        let _ = unsafe { SetForegroundWindow(to) };
    }
}

/// Every top-level window, front first, as raw handles.
fn windows() -> Vec<usize> {
    top_level().into_iter().map(|w| w.0.addr()).collect()
}

/// The window raw handle `addr` names; it may be gone since.
fn handle(addr: usize) -> HWND {
    HWND(std::ptr::without_provenance_mut(addr))
}

/// True when `hwnd` is another app's window the focus may go back to.
pub(super) fn typable(hwnd: HWND) -> bool {
    traits(hwnd).typable()
}
