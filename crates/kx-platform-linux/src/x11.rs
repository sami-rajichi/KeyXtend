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
mod floor;
mod frame;
#[cfg(target_os = "linux")]
mod front;
#[cfg(target_os = "linux")]
mod guard;
#[cfg(target_os = "linux")]
mod nudge;
#[cfg(target_os = "linux")]
mod ops;
mod order;
#[cfg(target_os = "linux")]
mod place;
mod plan;
mod scale;
#[cfg(target_os = "linux")]
mod screens;
mod settle;
#[cfg(target_os = "linux")]
mod spot;
mod table;
#[cfg(target_os = "linux")]
mod task;
#[cfg(target_os = "linux")]
mod wait;
#[cfg(target_os = "linux")]
mod watch;

// The layouts, the typing, the shortcuts, the scroll target and Snip reuse the connection and the reads.
#[cfg(target_os = "linux")]
pub(crate) use conn::{Link, X, lock};
#[cfg(target_os = "linux")]
pub use guard::X11Guard;
#[cfg(target_os = "linux")]
pub use screens::X11Screens;
#[cfg(target_os = "linux")]
pub use task::X11TaskButton;
#[cfg(target_os = "linux")]
pub(crate) use {
    area::short,
    screens::{areas, whole},
    spot::{at, client, frame_box, pointer},
    wait::next_event,
};
