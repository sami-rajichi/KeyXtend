//! The X11 side of the Linux adapter (P15, ADR-0074): every Qt window goes through X11, natively on X11 and through
//! Xwayland on Wayland, so one route serves both. The plans, the stacking order and the screens' maths are pure and
//! tested everywhere; the OS calls, over x11rb's pure-Rust connection, run on Linux alone.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "The plans and the maths serve only the Linux guard and screens; tests cover them everywhere."
    )
)]

mod area;
#[cfg(target_os = "linux")]
mod conn;
#[cfg(target_os = "linux")]
mod front;
#[cfg(target_os = "linux")]
mod guard;
#[cfg(target_os = "linux")]
mod ops;
mod order;
mod plan;
#[cfg(target_os = "linux")]
mod screens;
mod table;
#[cfg(target_os = "linux")]
mod watch;

// The layouts, the typing and the shortcuts reuse the connection.
#[cfg(target_os = "linux")]
pub(crate) use conn::{Link, X, lock};
#[cfg(target_os = "linux")]
pub use guard::X11Guard;
#[cfg(target_os = "linux")]
pub use screens::X11Screens;
