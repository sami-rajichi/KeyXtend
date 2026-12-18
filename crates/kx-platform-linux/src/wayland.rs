//! Typing and scrolling on Wayland (P15, ADR-0075, ADR-0083): one `RemoteDesktop` portal session asks once for the
//! keyboard and the pointer, keeps a restore token so the system's dialog shows only the first time, and hands over an
//! EIS socket; keys then go as evdev codes in the compositor's own keymap. All but the portal and EIS calls is pure and
//! tested everywhere; those run on Linux alone, on the `kx-wayland` thread.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux session asks the portal; tests cover the rules everywhere."
    )
)]

mod again;
mod device;
#[cfg(target_os = "linux")]
mod eis;
#[cfg(target_os = "linux")]
mod input;
mod keyboard;
mod known;
mod lights;
mod pointer;
#[cfg(target_os = "linux")]
mod portal;
mod token;
#[cfg(target_os = "linux")]
mod wait;
#[cfg(target_os = "linux")]
mod wire;

#[cfg(target_os = "linux")]
pub use input::WaylandInput;
pub(crate) use known::InFront;
#[cfg(target_os = "linux")]
pub(crate) use pointer::Trip;
#[cfg(target_os = "linux")]
pub(crate) use wait::within;

/// The session's EIS keyboard, which every port that types shares.
#[cfg(target_os = "linux")]
pub(crate) type EisKeyboard = keyboard::Keyboard<EisKeys>;

/// The keyboard's wire.
#[cfg(target_os = "linux")]
type EisKeys = wire::EisWire<reis::ei::Keyboard>;

/// That keyboard in the layout in front.
#[cfg(target_os = "linux")]
pub(crate) type EisRoute = known::Known<EisKeys>;

/// The session's EIS pointer, which the scroll target turns the wheel with.
#[cfg(target_os = "linux")]
pub(crate) type EisPointer = pointer::Pointer<wire::EisWire<wire::Mouse>>;

/// The devices the EIS thread follows.
#[cfg(target_os = "linux")]
#[derive(Clone)]
struct EisDevices {
    keyboard: Arc<EisKeyboard>,
    pointer: Arc<EisPointer>,
    again: Arc<again::Again>,
}

#[cfg(target_os = "linux")]
impl EisDevices {
    /// No device yet; a key or a scroll that finds none wakes the thread.
    fn new() -> Self {
        let again = Arc::default();
        Self {
            keyboard: Arc::new(keyboard::Keyboard::new(lights::caps, Arc::clone(&again))),
            pointer: Arc::new(pointer::Pointer::new(Arc::clone(&again))),
            again,
        }
    }

    /// Device `id` may send from now on, or not.
    fn resume(&self, id: &reis::event::Device, on: bool) {
        self.keyboard.update(id, |held| held.resumed = on);
        self.pointer.resume(id, on);
        self.again.told();
    }

    /// Stops both, as the link ended.
    fn clear(&self) {
        self.keyboard.clear();
        self.pointer.clear();
    }
}

use serde::Deserialize;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::sync::Arc;
use std::sync::LazyLock;
use std::time::Duration;

/// The table's text.
const TEXT: &str = include_str!("wayland.toml");

/// The shipped table; a test proves it reads, and one that does not leaves typing off.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The Wayland typing table (`wayland.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub portal: Portal,
    pub token: Token,
    pub eis: Eis,
    pub lights: Lights,
}

/// The portal's version and each call's wait.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Portal {
    pub version: u32,
    pub wait_ms: u64,
    pub back_ms: u64,
}

/// The restore token's file and what a token may hold.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Token {
    pub file: String,
    pub mode: u32,
    pub max_bytes: usize,
    pub chars: String,
}

/// The EIS client's name, its wait and the largest keymap it reads.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Eis {
    pub name: String,
    pub wait_ms: u64,
    pub max_keymap: usize,
}

/// The keyboards' lights as the kernel shows them: their folder, how a Caps Lock light's name ends, its level's file and
/// the level that is off.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lights {
    pub root: PathBuf,
    pub caps: String,
    pub file: String,
    pub off: String,
}

impl Portal {
    /// The longest wait for one portal call.
    pub(crate) fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }
}

/// The longest a key or a scroll waits for a link that ended to come back.
fn back() -> Duration {
    let table = TABLE.as_ref();
    table.map_or(Duration::ZERO, |t| Duration::from_millis(t.portal.back_ms))
}

impl Eis {
    /// The longest wait for the handshake and for each write of keys.
    pub(crate) fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }
}

/// Why typing on Wayland is off until the next key wants it; each is logged by its name alone.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// No session bus, or no `RemoteDesktop` portal on it.
    NoPortal,
    /// The portal is older than the table's version, or none answered with its version.
    Old,
    /// A portal step that answers at once took longer than the table's wait.
    Late,
    /// The user or the system refused the keyboard.
    Refused,
    /// The EIS socket gave no keyboard in time, or broke.
    Eis,
    /// The thread could not start, the table did not read, or the portal failed otherwise.
    Other,
    /// The last handle went, so the thread ends.
    Closed,
}

#[cfg(test)]
mod tests;
