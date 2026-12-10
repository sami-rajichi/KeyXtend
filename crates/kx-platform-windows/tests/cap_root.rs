//! The lift-back cap with an owned window, such as a tip over the keyboard: past the cap a told tip and the owner it
//! drops stay down, and the owner still comes back as the pause ends though the tip is gone by then.
#![cfg(windows)]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "makes, drops, deafens and destroys its own windows; a failed setup should fail the test"
)]

mod capkit;

use std::sync::atomic::{AtomicIsize, Ordering};

use capkit::{MAX, WINDOW, Window, wait_for};
use kx_platform::ui::WindowGuard;
use kx_platform_windows::window::{WinGuard, guard_own};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_WINDOWPOSCHANGED, WNDPROC,
};

/// The guard's procedure on the owner, which the deaf one hands every other message to.
static GUARDED: AtomicIsize = AtomicIsize::new(0);

/// The owner's procedure past the guard's, deaf to its own moves: only the told tip hears the drop.
unsafe extern "system" fn deaf(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_WINDOWPOSCHANGED {
        return LRESULT(0);
    }
    // SAFETY: the value is the guard's own procedure, as `SetWindowLongPtrW` gave it back.
    let guarded: WNDPROC = unsafe { std::mem::transmute(GUARDED.load(Ordering::SeqCst)) };
    // SAFETY: hands our own window's message to the procedure it had before.
    unsafe { CallWindowProcW(guarded, hwnd, msg, wparam, lparam) }
}

/// Puts `deaf` before the guard's procedure on our own window `hwnd`.
fn deafen(hwnd: HWND) {
    let proc = deaf as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
    // SAFETY: our own window on this thread; `deaf` hands on every message but its moves.
    let before = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, (proc as usize).cast_signed()) };
    GUARDED.store(before, Ordering::SeqCst);
}

#[test]
fn past_the_cap_a_dropped_owner_comes_back_though_the_told_tip_is_gone() {
    WinGuard.cap_lifts(MAX, WINDOW);
    let owner = Window::shown(None);
    let tip = Window::shown(Some(owner.0));
    assert_eq!(guard_own(&[], None), Ok(2));
    deafen(owner.0);
    for n in 0..MAX {
        tip.drop_out();
        assert!(owner.top() && tip.top(), "lift {n} is under the cap");
    }
    tip.drop_out();
    assert!(!owner.top(), "past the cap the owner waits");
    drop(tip);
    assert!(
        wait_for(|| owner.top()),
        "the owner comes back as the pause ends"
    );
}
