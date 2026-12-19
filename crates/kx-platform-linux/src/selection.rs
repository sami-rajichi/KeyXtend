//! The focused box's selection on Linux (P15, ADR-0099): its kind and boxes over the accessibility bus, heard at each
//! focus, caret and selection change, with no text read but at Translate's click. The run is `kx_platform::selection`'s;
//! the rules over the boxes are pure and tested everywhere.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux watch places boxes; tests cover the rules everywhere."
    )
)]

mod place;
#[cfg(target_os = "linux")]
mod probe;

#[cfg(target_os = "linux")]
pub(crate) use place::near;
#[cfg(target_os = "linux")]
pub use probe::LinuxSelectionWatch;

#[cfg(test)]
mod tests;
