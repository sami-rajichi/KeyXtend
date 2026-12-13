//! The Linux adapter (P15): the clock, the folders, the session, Qt through X11 and the ports Linux has so far (see
//! the README). Every other port answers through `kx_platform::absent` until its own hands-on check.

// Backstop to the workspace lint: each unsafe block still needs its own scoped allow.
#![deny(unsafe_code)]

#[cfg(target_os = "linux")]
mod bus;
pub mod calendar;
pub mod dirs;
pub mod disk;
pub mod inject;
pub mod instance;
mod keycodes;
pub mod keyguard;
mod keymap;
pub mod layouts;
#[cfg(target_os = "linux")]
mod listen;
pub mod look;
pub mod memory;
pub mod open;
mod platform;
pub mod qt;
pub mod session;
mod ships;
pub mod shortcuts;
#[cfg(test)]
mod testbus;
pub mod tray;
pub mod wayland;
pub mod x11;

pub use platform::LinuxPlatform;
pub use session::{Desktop, Server, Session, SessionError};
pub use ships::ships;
