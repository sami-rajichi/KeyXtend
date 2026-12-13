//! The macOS adapter (P15): its tables alone for now. `dirs.toml` names the user's Application Support folder and
//! `ships.toml` the modules macOS offers; the clock and folders are `kx_platform::PlainPlatform`, and every other port
//! answers through `kx_platform::absent` until a hands-on check on a real Mac.

#![forbid(unsafe_code)]

mod dirs;
mod ships;

pub use dirs::open;
pub use ships::ships;

/// The macOS `Platform`: the shared clock and the folders `dirs.toml` names.
pub type MacPlatform = kx_platform::PlainPlatform;
