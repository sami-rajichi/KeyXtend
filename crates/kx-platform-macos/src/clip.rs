//! The clipboard on macOS (P15, spec §7, ADR-0034, ADR-0090): a watch on the general pasteboard's change count that
//! tells each copy, marked copy, copy of ours and clear, a writer, and what is at copied paths. The table and the
//! rules are pure and tested everywhere; the pasteboard's calls run on a Mac alone.

#[cfg(target_os = "macos")]
mod board;
mod offer;
#[cfg(target_os = "macos")]
mod read;
#[cfg(target_os = "macos")]
mod watch;
#[cfg(target_os = "macos")]
mod writer;

#[cfg(target_os = "macos")]
pub use watch::MacClipboard;
#[cfg(target_os = "macos")]
pub use writer::MacClipboardWriter;

use kx_platform::clip::{Formats, Names};
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("clip.toml");

/// The shipped table; a test proves it reads, and one that does not refuses every watch and write.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The clipboard table (`clip.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    types: Types,
    marks: Marks,
    watch: Pace,
}

/// Each kind's types, the first tried first.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Types {
    text: Vec<String>,
    html: Vec<String>,
    rtf: Vec<String>,
    png: Vec<String>,
    files: Vec<String>,
}

/// The "leave me out of history" marks, and who copied.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Marks {
    skip: Vec<String>,
    hints: Vec<String>,
    own: String,
    own_bytes: usize,
    lent: String,
    source: String,
}

/// How often the watch looks, and how long it lets a copy settle.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pace {
    poll_ms: u64,
    settle_ms: u64,
}

impl Types {
    /// Every type by name; a type's place here is its number.
    fn all(&self) -> impl Iterator<Item = &String> {
        let kinds = [&self.files, &self.html, &self.rtf, &self.text, &self.png];
        kinds.into_iter().flatten()
    }

    /// The number of type `name`.
    fn number(&self, name: &str) -> Option<u32> {
        let at = self.all().position(|n| n == name)?;
        u32::try_from(at).ok()
    }

    /// The name of type `number`.
    fn name(&self, number: u32) -> Option<&str> {
        let at = usize::try_from(number).ok()?;
        self.all().nth(at).map(String::as_str)
    }

    /// The numbers of those of `held` we know.
    fn known(&self, held: &[String]) -> Vec<u32> {
        held.iter().filter_map(|name| self.number(name)).collect()
    }

    /// True for the type that holds files.
    fn is_file(&self, name: &str) -> bool {
        self.files.iter().any(|f| f == name)
    }

    /// What a copy is read from.
    fn formats(&self) -> Option<Formats> {
        let names = Names {
            files: &self.files,
            html: &self.html,
            rtf: &self.rtf,
            text: &self.text,
            png: &self.png,
        };
        Formats::of(&names, |name| self.number(name))
    }
}

impl Marks {
    /// True when a copy offering `held` asks to be left out, or is our lent one.
    fn on(&self, held: &[String]) -> bool {
        let mark = |name: &String| *name == self.lent || self.skip.contains(name);
        held.iter().any(mark)
    }
}

impl Pace {
    /// The time between two looks.
    const fn poll(&self) -> Duration {
        Duration::from_millis(self.poll_ms)
    }

    /// The time a copy is given to be whole.
    const fn settle(&self) -> Duration {
        Duration::from_millis(self.settle_ms)
    }
}

#[cfg(test)]
mod tests;
