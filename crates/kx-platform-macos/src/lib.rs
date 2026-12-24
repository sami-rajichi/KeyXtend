//! The macOS adapter (P15): the clock, the folders and the ports macOS has so far (see the README). Every other port
//! answers through `kx_platform::absent`, and nothing ships until a hands-on check on a real Mac (ADR-0076).

// Backstop to the workspace lint: each unsafe block still needs its own scoped allow.
#![deny(unsafe_code)]
#![cfg_attr(
    not(target_os = "macos"),
    allow(
        dead_code,
        reason = "Only macOS runs the tables and plans; tests cover them everywhere."
    )
)]

mod ax;
#[cfg(target_os = "macos")]
mod caps;
pub mod clip;
mod dirs;
#[cfg(target_os = "macos")]
pub mod field;
#[cfg(target_os = "macos")]
mod front;
#[cfg(target_os = "macos")]
pub mod guard;
pub mod inject;
mod keycodes;
pub mod keyguard;
mod keymap;
pub mod layouts;
#[cfg(target_os = "macos")]
pub mod look;
#[cfg(target_os = "macos")]
mod mainloop;
#[cfg(target_os = "macos")]
pub mod open;
pub mod places;
pub mod power;
pub mod qt;
pub mod screens;
pub mod scroll;
mod ships;
pub mod shortcuts;
pub mod signin;
#[cfg(target_os = "macos")]
pub mod task;
#[cfg(target_os = "macos")]
pub mod tray;
#[cfg(target_os = "macos")]
pub mod volumes;
#[cfg(target_os = "macos")]
mod windows;

pub use dirs::open;
pub use ships::ships;

/// The macOS `Platform`: the shared clock and the folders `dirs.toml` names.
pub type MacPlatform = kx_platform::PlainPlatform;
