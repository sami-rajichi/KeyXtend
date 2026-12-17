//! Scrolling another app where no system call scrolls a window from afar (P15, ADR-0083, ADR-0091): the pointer goes to
//! the target, turns the wheel there and comes back. Each adapter gives its windows and its wheel as a `Desk`; the run,
//! the notches owed and the kept entry are pure, so tested everywhere.

mod entry;
mod owed;
mod run;

pub use entry::{Entries, Entry};
pub use run::{Desk, Found, Pointer, Run};

use serde::Deserialize;

/// How lines become notches of the wheel; each adapter's table holds it.
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wheel {
    /// The lines one notch turns.
    pub lines: f64,
    /// The most notches one turn sends.
    pub most: u32,
    /// How near the place the pointer came back to, in the adapter's pixels, an entry is still our own trip's.
    pub back_px: i32,
}
