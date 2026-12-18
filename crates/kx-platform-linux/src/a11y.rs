//! The accessibility bus (P15, ADR-0086): what has the focus in any app, as apps tell screen readers. The table and the
//! rules over a box's facts are pure and tested everywhere; `tree` asks the apps and `ears` hears them, on Linux alone.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux watch asks the bus; tests read the table everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod ears;
mod facts;
#[cfg(target_os = "linux")]
mod last;
#[cfg(target_os = "linux")]
mod term;
#[cfg(target_os = "linux")]
mod tree;

#[cfg(target_os = "linux")]
pub(crate) use ears::{Ears, Heard, Wants};
#[cfg(target_os = "linux")]
pub(crate) use facts::Facts;
#[cfg(target_os = "linux")]
pub(crate) use last::{Last, retaken};
#[cfg(target_os = "linux")]
pub(crate) use term::{Sight, terminal};
#[cfg(target_os = "linux")]
pub(crate) use tree::{Fault, Mine, Node, Tree};

use crate::bus::Ask;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("a11y.toml");

/// The shipped table; a test proves it reads, and one that does not leaves every box unknown.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The accessibility table (`a11y.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    join_ms: u64,
    address: Ask,
    switch: Switch,
    registry: Ask,
    focus: Event,
    left: Event,
    turned: Event,
    caret: Event,
    selected: Event,
    element: Element,
    text: Text,
    coords: Coords,
    roles: Roles,
    states: States,
    hidden: Hidden,
}

impl Table {
    /// How long joining the bus may take.
    pub(crate) fn join(&self) -> Duration {
        Duration::from_millis(self.join_ms)
    }
}

/// Where a box is counted from: the screen, or the app's window, which is all an app knows on Wayland.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    Screen,
    Window,
}

impl Coords {
    /// The number AT-SPI takes for `origin`.
    fn of(&self, origin: Origin) -> u32 {
        match origin {
            Origin::Screen => self.screen,
            Origin::Window => self.window,
        }
    }
}

/// The switch apps look at, a property.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Switch {
    interface: String,
    name: String,
}

/// An event: what the registry is asked for, and the signal it comes as, with its first argument when that tells it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    ask: String,
    interface: String,
    member: String,
    detail: Option<String>,
}

/// An element's own calls.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Element {
    interface: String,
    role: String,
    states: String,
}

/// A text's calls and its caret's property.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    interface: String,
    caret: String,
    read: String,
    selections: String,
    selection: String,
    range: String,
    char: String,
}

/// Where boxes are counted from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Coords {
    screen: u32,
    window: u32,
}

/// The roles that tell a box's kind.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Roles {
    password: u32,
    text: Vec<u32>,
    terminal: Vec<u32>,
}

/// The states that tell it, as bits.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct States {
    editable: u32,
    focused: u32,
    lines: u32,
    read_only: u32,
}

/// How a box that hides its text is told by what it shows.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hidden {
    marks: String,
    look: u16,
}

impl Hidden {
    /// True when `shown`, a box's first characters, are one mark over and over.
    fn hides(&self, shown: &str) -> bool {
        let mut chars = shown.chars();
        let first = chars.next().filter(|c| self.marks.contains(*c));
        first.is_some_and(|mark| chars.all(|c| c == mark))
    }
}

#[cfg(test)]
mod tests;
