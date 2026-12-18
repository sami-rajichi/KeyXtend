//! The clipboard through Wayland's data control on a live compositor that offers it, such as KDE's (ADR-0098). Run in
//! such a session with `--ignored --test-threads=1`, as the tests share the seat's clipboard.
#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

mod clip;
