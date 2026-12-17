//! The writer: it fills the pasteboard, which keeps the copy itself, so nothing of ours stays to answer for it.

use super::board::{Board, Place, url};
use super::offer::items;
use super::{TABLE, Table};
use kx_module_api::ports::{ClipError, ClipPart, ClipWait, ClipboardWriter};
use kx_platform::clip::{Write, fresh};
use objc2::rc::autoreleasepool;
use std::sync::LazyLock;

/// This run's token, random bytes of the table's length, the same for the whole run and never logged (ADR-0073);
/// `None` without random bytes, so our copies then read as marked.
static TOKEN: LazyLock<Option<Vec<u8>>> =
    LazyLock::new(|| TABLE.as_ref().and_then(|t| fresh(t.marks.own_bytes)));

/// This run's token.
pub(super) fn token() -> Option<&'static [u8]> {
    TOKEN.as_deref()
}

/// Sets the Mac's clipboard; a write carries this run's token, asks to be left out of histories and stays on this Mac,
/// but a kept one.
#[derive(Clone, Debug, Default)]
pub struct MacClipboardWriter(pub(super) Place);

impl MacClipboardWriter {
    /// Writes the system's clipboard.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the clipboard to `parts` with the marks of a `kind` write.
    fn put(&self, parts: &[ClipPart], kind: Write, wait: ClipWait) -> Result<(), ClipError> {
        let t: &Table = TABLE.as_ref().ok_or(ClipError::Refused)?;
        autoreleasepool(|_| {
            let all = items(t, parts, kind, token(), url).ok_or(ClipError::Io)?;
            Board::open(&self.0, wait)?.put(&all, kind != Write::Kept)
        })
    }
}

impl ClipboardWriter for MacClipboardWriter {
    fn write(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Hidden, wait)
    }

    fn write_lent(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Lent, wait)
    }

    fn write_kept(&self, parts: &[ClipPart], wait: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Kept, wait)
    }
}
