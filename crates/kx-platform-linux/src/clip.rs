//! The clipboard on Linux (P15, spec §7, ADR-0034): a watch on X11's `CLIPBOARD` selection that tells each copy, marked
//! copy, copy of ours and clear, a writer that owns the selection and answers for it, and what is at copied paths. Where
//! the compositor offers Wayland's data control, as KDE does, `wl` does the same through it (ADR-0098). The table, the
//! targets and the rules are pure and tested everywhere; the X11 and Wayland calls run on Linux alone.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux clipboard uses the table and the rules; tests cover them everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod app;
mod last;
#[cfg(target_os = "linux")]
mod link;
mod mimes;
mod offer;
#[cfg(target_os = "linux")]
mod read;
mod send;
#[cfg(target_os = "linux")]
mod serve;
#[cfg(target_os = "linux")]
mod watch;
#[cfg(target_os = "linux")]
mod wl;
#[cfg(target_os = "linux")]
mod writer;

#[cfg(target_os = "linux")]
pub use watch::LinuxClipboard;
#[cfg(target_os = "linux")]
pub use wl::{WaylandClipboard, WaylandClipboardWriter, offered};
#[cfg(target_os = "linux")]
pub use writer::LinuxClipboardWriter;

use kx_platform::clip::{Formats, Names};
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("clip.toml");

/// The shipped table; a test proves it reads, and one that does not refuses every watch and write.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The clipboard table (`clip.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    x11: X11,
    targets: Targets,
    marks: Marks,
    limits: Limits,
    app: App,
    wayland: Wayland,
}

/// X11's own names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct X11 {
    selection: String,
    targets: String,
    incr: String,
    multiple: String,
    pairs: String,
    protocol: Vec<String>,
}

/// Each kind's targets, the first tried first.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Targets {
    text: Vec<String>,
    html: Vec<String>,
    rtf: Vec<String>,
    png: Vec<String>,
    files: Vec<String>,
    file_list: String,
    copy_word: String,
}

/// The "leave me out of history" marks.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Marks {
    hint: String,
    secret: String,
    own: String,
    own_bytes: usize,
    lent: String,
}

/// How long and how much one transfer may take.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Limits {
    reply_ms: u64,
    piece: usize,
    sends: usize,
}

/// Wayland's data control (ADR-0098): the versions we speak and the most mime names kept per copy.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wayland {
    seat: u32,
    manager: u32,
    most_mimes: usize,
}

/// How the app behind a copy is named.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct App {
    name_chars: usize,
}

impl Targets {
    /// What a copy is read from, each target by its `atom`; `None` when one has none.
    fn formats(&self, atom: impl Fn(&str) -> Option<u32>) -> Option<Formats> {
        let names = Names {
            files: &self.files,
            html: &self.html,
            rtf: &self.rtf,
            text: &self.text,
            png: &self.png,
        };
        Formats::of(&names, atom)
    }
}

impl Limits {
    /// The longest wait for one answer or piece.
    fn reply(&self) -> Duration {
        Duration::from_millis(self.reply_ms)
    }
}

/// Whether the clipboard holds a copy now, asking the compositor where `wayland` and it offers data control, else the X
/// server; never another app.
#[cfg(target_os = "linux")]
pub(crate) fn holds(wayland: bool) -> bool {
    let held = if wayland && offered() {
        wl::held()
    } else {
        link::owned()
    };
    held.unwrap_or(false)
}

#[cfg(test)]
mod tests;
