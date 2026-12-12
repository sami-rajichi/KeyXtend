//! The clipboard (spec §7, ADR-0034): a watch that tells each copy, marked copy, copy of ours and clear, a writer that
//! sets parts with our marker and this run's token (ADR-0073), or neither for a kept snip (ADR-0056), and what is at
//! copied paths. The table and the rules are pure; the Win32 calls are Windows-only.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Only the Windows clipboard runs this logic; tests cover it everywhere."
    )
)]

#[cfg(windows)]
mod app;
mod facts;
mod gather;
mod hdrop;
mod marks;
#[cfg(windows)]
pub mod open;
mod own;
mod parts;
#[cfg(windows)]
mod read;
#[cfg(windows)]
mod watch;
#[cfg(windows)]
mod write;

use std::sync::LazyLock;

use kx_module_api::ports::ClipError;
use serde::Deserialize;
use thiserror::Error;

#[cfg(any(windows, test))]
pub(crate) use facts::facts;
pub(crate) use marks::Marks;
pub use marks::private_by;
#[cfg(windows)]
pub use marks::{marked, markers, probes};
#[cfg(windows)]
pub use read::read_text;
#[cfg(windows)]
pub use watch::WinClipboard;
#[cfg(windows)]
pub use write::{WinClipboardWriter, write_text};

/// The format table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("clip.toml");

/// The shipped table, parsed once; tests prove it parses.
static SHIPPED: LazyLock<Result<Table, TableError>> = LazyLock::new(|| Table::parse(TABLE));

/// The shipped table. One that does not parse refuses every watch and write, so no marked copy is ever read.
pub(crate) fn table() -> Result<&'static Table, ClipError> {
    SHIPPED.as_ref().map_err(|e| {
        tracing::warn!(error = %e, "the clipboard table does not parse");
        ClipError::Refused
    })
}

/// Why the format table is unusable.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub(crate) enum TableError {
    /// The table is not TOML of the expected shape, or names a key it does not know.
    #[error("the clipboard table does not parse: {0}")]
    Parse(String),
    /// A name, a marker list or a limit is empty.
    #[error("the clipboard table has an empty name, marker list or limit")]
    Empty,
    /// Our own marker is none the watch skips, so our writes would come back as copies.
    #[error("the clipboard table's own marker is not one the watch skips")]
    Unmarked,
}

/// The format table: the markers, the registered formats we keep, and the app-name limits.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    /// Formats whose presence alone marks a copy.
    skip: Vec<String>,
    /// Formats holding a 32-bit number, where 0 marks a copy.
    skip_zero: Vec<String>,
    /// The marker each write of ours sets to 0.
    pub(crate) marker: String,
    /// The cloud switch each write of ours sets to 0.
    pub(crate) cloud_off: String,
    /// Our own format, holding this run's token on each hidden write of ours.
    pub(crate) own: String,
    /// The token's length in bytes.
    pub(crate) own_bytes: usize,
    /// The HTML format's name.
    pub(crate) html: String,
    /// The RTF format's name.
    pub(crate) rtf: String,
    /// The PNG format's name.
    pub(crate) png: String,
    /// The format that tells a copy of files from a move.
    pub(crate) drop_effect: String,
    /// How an app's name is read.
    pub(crate) app: AppTable,
}

/// How the app behind a copy is named.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppTable {
    /// The most bytes of version information read.
    pub(crate) version_bytes: u32,
    /// The longest app name kept, in characters.
    pub(crate) name_chars: usize,
}

impl Table {
    /// Reads and checks the table in `text`.
    pub(crate) fn parse(text: &str) -> Result<Self, TableError> {
        let t: Self = toml::from_str(text).map_err(|e| TableError::Parse(e.to_string()))?;
        let names = [
            &t.marker,
            &t.cloud_off,
            &t.own,
            &t.html,
            &t.rtf,
            &t.png,
            &t.drop_effect,
        ];
        let blank = t
            .skip
            .iter()
            .chain(&t.skip_zero)
            .chain(names)
            .any(|n| n.trim().is_empty());
        let no_marks = t.skip.is_empty() && t.skip_zero.is_empty();
        let zero = t.own_bytes == 0 || t.app.version_bytes == 0 || t.app.name_chars == 0;
        if blank || no_marks || zero {
            return Err(TableError::Empty);
        }
        if !t.marks().has(&t.marker) {
            return Err(TableError::Unmarked);
        }
        Ok(t)
    }

    /// The markers the product's watch skips.
    pub(crate) fn marks(&self) -> Marks {
        Marks::new(self.skip.clone(), self.skip_zero.clone())
    }
}

#[cfg(test)]
mod tests;
