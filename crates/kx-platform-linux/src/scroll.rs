//! Scrolling other apps on Linux (P15, ADR-0083): the pointer goes to the target, turns the wheel and comes back in one
//! write, through `XTest` on X11 or the portal's EIS pointer on Wayland. The run is pure over `Desk` and tested
//! everywhere; `desk` reads the windows through X11, on Wayland through Xwayland.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux desk scrolls; tests cover the run everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod desk;
mod entry;
mod owed;
mod run;
#[cfg(target_os = "linux")]
mod xtest;

#[cfg(target_os = "linux")]
pub use desk::LinuxScroll;
pub use entry::Entries;
#[cfg(target_os = "linux")]
pub(crate) use entry::Entry;

use kx_module_api::ports::Dir;
use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("scroll.toml");

/// The shipped table; a test proves it reads, and one that does not leaves scrolling refused.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The scroll table (`scroll.toml`).
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    wheel: Wheel,
    buttons: Buttons,
    pub eis: Eis,
}

/// How lines become notches of the wheel.
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wheel {
    lines: f64,
    most: u32,
    back_px: i32,
}

/// X11's wheel buttons.
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buttons {
    up: u8,
    down: u8,
    left: u8,
    right: u8,
}

impl Buttons {
    /// The button that turns the wheel towards `dir`.
    const fn of(self, dir: Dir) -> u8 {
        match dir {
            Dir::Up => self.up,
            Dir::Down => self.down,
            Dir::Left => self.left,
            Dir::Right => self.right,
        }
    }
}

/// The EIS wheel.
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Eis {
    step: i32,
}

impl Eis {
    /// One notch towards `dir`, across and down.
    pub(crate) const fn step(self, dir: Dir) -> [i32; 2] {
        match dir {
            Dir::Up => [0, -self.step],
            Dir::Down => [0, self.step],
            Dir::Left => [-self.step, 0],
            Dir::Right => [self.step, 0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_turns_whole_notches_each_way_by_its_own_button() {
        let t = TABLE.as_ref().expect("the shipped scroll table reads");
        assert!(t.wheel.lines > 0.0 && t.wheel.most > 0 && t.wheel.back_px >= 0);
        assert_eq!(Dir::ALL.map(|d| t.buttons.of(d)), [4, 5, 6, 7]);
        let steps = [[0, -120], [0, 120], [-120, 0], [120, 0]];
        assert_eq!(Dir::ALL.map(|d| t.eis.step(d)), steps);
    }
}
