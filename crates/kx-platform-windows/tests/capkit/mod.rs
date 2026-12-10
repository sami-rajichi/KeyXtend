//! What the lift-cap test binaries share: our own topmost no-focus windows just outside every screen, and a message
//! loop that waits on a condition. The cap is one per process, so each binary holds one test.

use std::time::{Duration, Instant};

use kx_platform_windows::window::KEPT;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GWL_EXSTYLE, GetSystemMetrics,
    GetWindowLongPtrW, HWND_NOTOPMOST, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW,
    QS_ALLINPUT, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow, TranslateMessage, WINDOW_EX_STYLE,
    WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::w;

/// Lifts the cap allows within `WINDOW`: sample values far under `[ui]`'s, so the test waits well under a second.
pub const MAX: u32 = 2;
/// The cap's window, which is also how long its pause lasts.
pub const WINDOW: Duration = Duration::from_millis(300);
/// The longest the test waits on the message loop for the pause to end.
const WAIT: Duration = Duration::from_secs(5);
/// The test window's side, in pixels.
const SIDE: i32 = 1;

/// Our topmost no-focus window, as Qt makes one, destroyed when dropped.
pub struct Window(pub HWND);

impl Window {
    /// Shown just outside every screen and owned by `owner`, if any, so nothing shows and the focus stays put.
    pub fn shown(owner: Option<HWND>) -> Self {
        // SAFETY: plain queries, then a window of the system's static class owned by this thread.
        let hwnd = unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN) - 2 * SIDE;
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN) - 2 * SIDE;
            let (ex, title) = (WINDOW_EX_STYLE(KEPT), w!("KeyXtend cap test"));
            CreateWindowExW(
                ex,
                w!("STATIC"),
                title,
                WS_POPUP,
                x,
                y,
                SIDE,
                SIDE,
                owner,
                None,
                None,
                None,
            )
        };
        let window = Self(hwnd.unwrap());
        // SAFETY: shows our own window without activating it; the answer is its old visibility.
        let _ = unsafe { ShowWindow(window.0, SW_SHOWNOACTIVATE) };
        window
    }

    /// True while it is in the topmost band.
    pub fn top(&self) -> bool {
        // SAFETY: a plain style query of our own window.
        let ex = unsafe { GetWindowLongPtrW(self.0, GWL_EXSTYLE) };
        u32::try_from(ex).unwrap() & WS_EX_TOPMOST.0 != 0
    }

    /// Drops it out of the topmost band, as another program would, then runs the messages that queued.
    pub fn drop_out(&self) {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        // SAFETY: moves our own window down in the z-order, never activating it.
        unsafe { SetWindowPos(self.0, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags) }.unwrap();
        pump();
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: destroys our own window on the thread that made it.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Runs every message queued for this thread, timers included.
pub fn pump() {
    let mut msg = MSG::default();
    // SAFETY: the usual loop over this thread's queue into a local message.
    unsafe {
        while PeekMessageW(&raw mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&raw const msg);
            DispatchMessageW(&raw const msg);
        }
    }
}

/// Runs this thread's messages until `done` holds, waiting on the queue between them; false after `WAIT`.
pub fn wait_for(done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + WAIT;
    while !done() {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        let ms = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: waits for a message to this thread, with no handles.
        let _ = unsafe { MsgWaitForMultipleObjects(None, false, ms, QS_ALLINPUT) };
        pump();
    }
    true
}
