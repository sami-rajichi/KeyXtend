//! A toggle key's state, such as Num Lock's or Caps Lock's, read through the input state of one of the gate's own
//! windows while it is in front. The gate's console thread takes no keyboard input, so its own copy can be stale.
#![cfg(windows)]

use kx_platform_windows::window::foreground;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CAPITAL, VK_NUMLOCK,
};

use crate::win;

/// The toggle bit of a key state.
const TOGGLED: i16 = 1;

/// True when key state `state` holds its toggle bit.
pub fn toggled(state: i16) -> bool {
    state & TOGGLED != 0
}

/// The thread whose input a toggle read shares: `own`'s `thread`, only while window `own` is the one in `front` and
/// runs on another thread than `me`.
pub fn attach_to(front: isize, own: isize, thread: u32, me: u32) -> Option<u32> {
    (front == own && thread != 0 && thread != me).then_some(thread)
}

/// True while Num Lock is on, read through our window `own` in front.
pub fn numlock_on(own: HWND) -> Result<bool, String> {
    toggle_on(own, VK_NUMLOCK, "Num Lock")
}

/// True while Caps Lock is on, read through our window `own` in front.
pub fn caps_on(own: HWND) -> Result<bool, String> {
    toggle_on(own, VK_CAPITAL, "Caps Lock")
}

/// True while toggle key `key`, named `name`, is on, read through the input state of our window `own` while it is in
/// front, as it has taken every key sent; an error, with nothing shared, while another window is in front.
#[allow(unsafe_code, reason = "Plain thread and key-state queries.")]
fn toggle_on(own: HWND, key: VIRTUAL_KEY, name: &str) -> Result<bool, String> {
    let thread = win::owner(own).1;
    // SAFETY: a plain query of this thread's id.
    let me = unsafe { GetCurrentThreadId() };
    let front = foreground();
    let Some(to) = attach_to(win::key(front), win::key(own), thread, me) else {
        return Err(format!(
            "{name} not read: {} is in front",
            win::describe(front)
        ));
    };
    // SAFETY: plain queries on our window's thread; the shared input state is let go before returning.
    unsafe {
        if !AttachThreadInput(me, to, true).as_bool() {
            return Err(format!(
                "{name} not read: the window's input could not be shared"
            ));
        }
        let state = GetKeyState(i32::from(key.0));
        let _ = AttachThreadInput(me, to, false);
        Ok(toggled(state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toggle_is_read_only_through_our_own_window_in_front() {
        let (ours, other, me) = (7, 9, 40);
        assert_eq!(attach_to(ours, ours, 41, me), Some(41));
        assert_eq!(
            attach_to(other, ours, 41, me),
            None,
            "another window in front"
        );
        assert_eq!(attach_to(ours, ours, 0, me), None, "a closed window");
        assert_eq!(attach_to(ours, ours, me, me), None, "the gate's own thread");
    }

    #[test]
    fn only_the_low_bit_is_the_toggle() {
        assert!(toggled(1) && toggled(i16::MIN | 1));
        assert!(!toggled(0) && !toggled(i16::MIN), "held down, not on");
    }

    #[test]
    fn caps_lock_with_no_window_of_ours_is_never_read_from_the_gates_own_thread() {
        let e = caps_on(HWND::default()).expect_err("no window to read through");
        assert!(e.starts_with("Caps Lock not read: "), "{e}");
    }
}
