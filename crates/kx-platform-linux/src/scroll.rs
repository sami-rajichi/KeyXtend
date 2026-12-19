//! Scrolling other apps on Linux (P15, ADR-0083): the pointer goes to the target, turns the wheel and comes back in one
//! write, through `XTest` on X11 or the portal's EIS pointer on Wayland. The run is `kx_platform_unix`'s; `desk` gives
//! it the windows, read through X11, on Wayland through Xwayland.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux desk scrolls; a test reads the table everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod desk;
#[cfg(target_os = "linux")]
mod xtest;

#[cfg(target_os = "linux")]
pub use desk::LinuxScroll;

use kx_module_api::ports::Dir;
use kx_platform_unix::scroll::Wheel;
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
    pub wheel: Wheel,
    buttons: Buttons,
    pub eis: Eis,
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
    nudge: f64,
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

    /// The hair before the first notch towards `dir`, across and down, in pixels.
    pub(crate) fn nudge(self, dir: Dir) -> [f64; 2] {
        self.step(dir).map(|d| f64::from(d.signum()) * self.nudge)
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
        let nudge = t.eis.nudge(Dir::Down)[1];
        assert!((0.04..0.5).contains(&nudge), "sent, yet far from a notch");
    }
}
