//! The Linux adapter (P15): the clock, the folders, the session, Qt through X11 and the ports Linux has so far (see
//! the README). Every other port answers through `kx_platform::absent` until its own hands-on check.

// Backstop to the workspace lint: each unsafe block still needs its own scoped allow.
#![deny(unsafe_code)]

mod a11y;
pub mod away;
mod bus;
pub mod clip;
#[cfg(target_os = "linux")]
pub mod crash;
pub mod dirs;
#[cfg(target_os = "linux")]
pub mod disk;
#[cfg(target_os = "linux")]
pub mod field;
pub mod inject;
mod keycodes;
pub mod keyguard;
mod keymap;
pub mod layouts;
#[cfg(target_os = "linux")]
mod listen;
pub mod look;
pub mod memory;
mod mounts;
pub mod open;
pub mod places;
mod platform;
pub mod pointer;
pub mod power;
pub mod qt;
pub mod scroll;
pub mod selection;
pub mod session;
mod ships;
pub mod shortcuts;
pub mod signin;
pub mod snip;
pub mod sound;
#[cfg(test)]
mod testbus;
pub mod tray;
mod uri;
pub mod voice;
pub mod wayland;
pub mod x11;

pub use platform::LinuxPlatform;
pub use session::{Desktop, Server, Session, SessionError};
pub use ships::ships;
