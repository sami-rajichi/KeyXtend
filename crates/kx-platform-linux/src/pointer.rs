//! The mouse hook on Linux (P15, ADR-0100): each mouse is grabbed through the kernel and spoken through a copy of it
//! made with `uinput`, so the module's engine decides every press on X11 and Wayland alike. The frames, the pointer's
//! place and the table are pure and tested everywhere; the devices and the hook's thread are Linux's alone.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux hook reads devices; tests cover the rules everywhere."
    )
)]

mod acts;
mod caps;
#[cfg(target_os = "linux")]
mod desk;
#[cfg(target_os = "linux")]
mod dev;
mod edges;
mod frame;
#[cfg(target_os = "linux")]
mod guard;
mod held;
#[cfg(target_os = "linux")]
mod hook;
mod host;
#[cfg(target_os = "linux")]
mod ioctl;
mod later;
mod met;
mod place;
#[cfg(target_os = "linux")]
mod rule;
#[cfg(target_os = "linux")]
mod run;
mod stats;
mod sys;

#[cfg(target_os = "linux")]
pub use hook::LinuxPointerHook;

use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("pointer.toml");

/// The shipped table; a test proves it reads, and one that does not leaves the hook refused.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The pointer table (`pointer.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    types: Types,
    syn: Syn,
    axes: Axes,
    buttons: Buttons,
    keys: Vec<u16>,
    touchpad: u16,
    devices: Devices,
    evioc: Evioc,
    uinput: Uinput,
    hook: Hook,
    setup: Setup,
    refused: Refused,
}

/// The kernel's event types.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Types {
    syn: u16,
    key: u16,
    rel: u16,
    abs: u16,
    msc: u16,
}

/// The two codes of a frame's end.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Syn {
    report: u16,
    dropped: u16,
}

/// The two axes' codes, for moves and places alike.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Axes {
    x: u16,
    y: u16,
}

/// The engine's three buttons.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buttons {
    left: u16,
    right: u16,
    middle: u16,
}

/// Where devices are, how our copy is told apart, and the hook's bounds.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Devices {
    folder: String,
    prefix: String,
    uinput: String,
    mark: String,
    most: usize,
    batch: usize,
    drain: usize,
    sys: Sys,
}

/// What the system lists of each device under `folder`: its name, and its abilities for each of `kinds`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sys {
    folder: String,
    name: String,
    caps: String,
    kinds: [String; 3],
}

/// The input devices' calls, in group `group`; `bits` and `abs` add the type or axis, and `room` sizes a read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Evioc {
    group: u8,
    id: u8,
    name: u8,
    props: u8,
    bits: u8,
    abs: u8,
    grab: u8,
    key: u8,
    room: usize,
}

/// The copy's calls, in group `group`, and the longest name it takes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Uinput {
    group: u8,
    create: u8,
    destroy: u8,
    setup: u8,
    abs: u8,
    evbit: u8,
    keybit: u8,
    relbit: u8,
    absbit: u8,
    mscbit: u8,
    propbit: u8,
    name: usize,
}

/// The hook's thread and guard: their names, the guard's beat and limit, the stop's wait, the gap after a press the
/// hook makes and the age at which the screens are read again, in ms.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hook {
    thread: String,
    guard: String,
    watch_ms: u64,
    stuck_ms: u64,
    stop_ms: u64,
    press_gap_ms: u64,
    screens_ms: u64,
}

/// The one-time setup: the password window's program, the shell with the flag that runs its script, the rule's file and
/// a package's own, the rule's mark on its devices and the system's own that gives the rights, the script's two steps,
/// and the rule.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Setup {
    prompt: String,
    shell: String,
    run: String,
    thread: String,
    rule: String,
    packaged: String,
    #[allow(dead_code, reason = "Only the package's removal reads it.")]
    tag: String,
    #[allow(dead_code, reason = "Only the package's removal reads it.")]
    rights: String,
    write: String,
    apply: String,
    lines: Vec<String>,
}

/// The kernel's codes of a mouse that was not had.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Refused {
    /// The system will not let us.
    denied: Vec<i32>,
    /// The device was pulled out.
    gone: Vec<i32>,
}

#[cfg(test)]
mod tests;
