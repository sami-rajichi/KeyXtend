//! The guard's lift-back cap on a real window, through the public port: past the cap a dropped window stays down,
//! then comes back by itself as the pause ends.
#![cfg(windows)]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "makes, drops and destroys its own window; a failed setup should fail the test"
)]

mod capkit;

use std::time::Instant;

use capkit::{MAX, WINDOW, Window, wait_for};
use kx_platform::ui::WindowGuard;
use kx_platform_windows::window::{WinGuard, guard_own, guarded};

#[test]
fn past_the_cap_a_dropped_window_stays_down_until_the_pause_ends_then_comes_back() {
    WinGuard.cap_lifts(MAX, WINDOW);
    let window = Window::shown(None);
    assert_eq!(guard_own(&[], None), Ok(1));
    assert!(guarded(window.0) && window.top());
    for n in 0..MAX {
        window.drop_out();
        assert!(window.top(), "lift {n} is under the cap");
    }
    let refused = Instant::now();
    window.drop_out();
    assert!(
        !window.top(),
        "the lift past the cap waits, its recheck too"
    );
    assert!(wait_for(|| window.top()), "it comes back as the pause ends");
    assert!(refused.elapsed() >= WINDOW, "and not before");
}
