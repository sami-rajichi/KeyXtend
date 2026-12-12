//! The fake watch's echo of a write (ADR-0073): each fake clipboard has its run's token, and a writer made from it
//! carries that token, so the watch tells our own hidden copy apart from another run's, as the platform does.

use super::{FakeClipboard, FakeClipboardWriter, WriteKind};
use kx_module_api::ports::{ClipNote, ClipPart};

impl FakeClipboard {
    /// A writer whose hidden writes carry this clipboard's token, as the platform's writer of the same run.
    #[must_use]
    pub fn writer(&self) -> FakeClipboardWriter {
        FakeClipboardWriter::with_token(self.token)
    }

    /// The watch tells `writer`'s last write as the platform would, and the clipboard holds what it left, marked when
    /// lent: a kept write is a copy, or a clear past an `Io` failure, a hidden one `Ours` when its token is this run's,
    /// else `Marked`. Nothing when `writer` wrote nothing or its last write failed otherwise.
    pub fn echo(&self, writer: &FakeClipboardWriter) {
        let Some((parts, kind)) = writer.last() else {
            return;
        };
        self.hold(said(&parts), kind == WriteKind::Lent);
        let note = match kind {
            WriteKind::Kept if parts.is_empty() => ClipNote::Cleared { app: None },
            WriteKind::Kept => ClipNote::Copied { parts, app: None },
            _ if writer.token == self.token => ClipNote::Ours,
            WriteKind::Marked | WriteKind::Lent => ClipNote::Marked { app: None },
        };
        self.push(note);
    }
}

/// The text among `parts`, as the clipboard then holds it.
pub(super) fn said(parts: &[ClipPart]) -> Option<&str> {
    parts.iter().find_map(|p| match p {
        ClipPart::Text(t) => Some(t.expose().as_str()),
        _ => None,
    })
}

#[cfg(test)]
mod tests;
