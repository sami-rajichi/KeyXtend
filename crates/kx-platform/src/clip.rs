//! The clipboard's neutral rules (ADR-0034, ADR-0073), shared by every adapter: what one look gathers from a copy, how
//! our own hidden copies are told from marked ones, and what is at copied paths.

mod facts;
mod formats;
mod gather;
mod token;
mod told;

pub use facts::{facts, facts_near};
pub use formats::{Formats, Names};
pub use gather::{Found, gather};
pub use token::fresh;
pub use told::{Write, capped, most_bytes, text, told};

use kx_module_api::ports::ImageCodec;

/// What a part is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Plain text.
    Text,
    /// HTML.
    Html,
    /// RTF.
    Rtf,
    /// An image in this codec.
    Image(ImageCodec),
    /// A file list.
    Files,
}

/// A part to read: what it is and the format that holds it, by the system's own number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    /// What it is read as.
    pub kind: Kind,
    /// The format to read it from.
    pub format: u32,
}

/// Whether `text` holds only white space and NULs, as a clear that blanks the clipboard leaves.
#[must_use]
pub fn blank(text: &str) -> bool {
    text.chars().all(|c| c.is_whitespace() || c == '\0')
}

/// How the watch tells a copy our markers or token keep unread.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// It holds this run's token.
    Ours,
    /// It holds a marker alone.
    Marked,
}

/// A copy holding this run's `token` is ours, markers or not, so a hidden write cut short before its markers is ours
/// too; one `marked` without it is marked; `None` for neither.
#[must_use]
pub const fn kept(token: bool, marked: bool) -> Option<Kept> {
    match (token, marked) {
        (true, _) => Some(Kept::Ours),
        (false, true) => Some(Kept::Marked),
        (false, false) => None,
    }
}

/// Whether `held`, our format's bytes on the clipboard, start with `token`, as the clipboard's memory may run past it;
/// an empty token is never ours.
#[must_use]
pub fn carries(held: &[u8], token: &[u8]) -> bool {
    !token.is_empty() && held.get(..token.len()) == Some(token)
}
