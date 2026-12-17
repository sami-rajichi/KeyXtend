//! Reading one copy: our own token and the markers first, then a clear, then each part sized before it is read. The
//! app is named after the clipboard closes, so no other app waits on our file reads.

use kx_module_api::ports::{
    AppRef, ClipConfig, ClipError, ClipNote, ClipPart, ClipWait, ImageCodec,
};
use kx_module_api::{Redacted, Zeroizing};
use kx_platform::clip::{Found, Kept, gather, kept};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT, DROPEFFECT_COPY};

use super::open::{self, Open};
use super::own::Own;
use super::parts::{Formats, Kind, UNITS_PER_CHAR, Want, png_end, text_of, until_nul};
use super::{Marks, Table, app, hdrop};

/// What one look at the clipboard saw, before its app is named.
enum Seen {
    Marked,
    Ours,
    Cleared,
    TooBig(u64),
    Copied(Vec<ClipPart>),
}

impl Seen {
    /// The note to tell, with the app that made the copy.
    fn note(self, app: Option<AppRef>) -> ClipNote {
        match self {
            Self::Marked => ClipNote::Marked { app },
            Self::Ours => ClipNote::Ours,
            Self::Cleared => ClipNote::Cleared { app },
            Self::TooBig(bytes) => ClipNote::TooBig { app, bytes },
            Self::Copied(parts) => ClipNote::Copied { parts, app },
        }
    }
}

/// The format ids of `table` and Windows' standard formats.
///
/// # Errors
/// `Refused` when Windows will not register a format.
pub(crate) fn ids(table: &Table) -> Result<Formats, ClipError> {
    Ok(Formats {
        text: u32::from(CF_UNICODETEXT.0),
        html: open::format_id(&table.html)?,
        rtf: open::format_id(&table.rtf)?,
        png: open::format_id(&table.png)?,
        dib_v5: u32::from(CF_DIBV5.0),
        dib: u32::from(CF_DIB.0),
        files: u32::from(CF_HDROP.0),
        effect: open::format_id(&table.drop_effect)?,
        copy: DROPEFFECT_COPY.0,
    })
}

/// What the clipboard holds now, opened for `owner`, a window of this thread; `Busy` past `cfg`'s wait. A copy holding
/// `own`'s token is ours, markers or not.
pub(crate) fn note(
    owner: HWND,
    cfg: &ClipConfig,
    (marks, own): (&Marks, Option<&Own>),
    formats: &Formats,
) -> ClipNote {
    let Ok(open) = open::open_for(owner, cfg.wait) else {
        return ClipNote::Busy;
    };
    let maker = app::owner();
    let seen = look(&open, cfg.max_bytes, (marks, own), formats);
    drop(open);
    seen.note(app::of(maker))
}

/// Our token and the markers first, then an empty clipboard, then the parts as `gather` fetches them. A blank text is
/// dropped, and alone it makes a clear.
fn look(
    open: &Open,
    max_bytes: u64,
    (marks, own): (&Marks, Option<&Own>),
    formats: &Formats,
) -> Seen {
    let token = own.is_some_and(|o| o.on(open));
    match kept(token, marks.on(open)) {
        Some(Kept::Ours) => return Seen::Ours,
        Some(Kept::Marked) => return Seen::Marked,
        None => {}
    }
    let held = open::formats(open);
    if held.is_empty() {
        return Seen::Cleared;
    }
    let wants = formats.pick(&held);
    let size = |format| open::size(open, format);
    match gather(&wants, max_bytes, size, |want| part(open, want)) {
        Err(bytes) => Seen::TooBig(bytes),
        Ok(Found { parts, blanked }) if parts.is_empty() && blanked => Seen::Cleared,
        Ok(Found { parts, .. }) => Seen::Copied(parts),
    }
}

/// The part `want` names; `None` when it cannot be read or holds nothing.
fn part(open: &Open, want: Want) -> Option<ClipPart> {
    let text = |b: &[u8]| Some(until_nul(b).to_vec()).filter(|t| !t.is_empty());
    Some(match want.kind {
        Kind::Text => ClipPart::Text(Redacted::new(unicode(open, usize::MAX).ok().flatten()?)),
        Kind::Html => ClipPart::Html(Redacted::new(open::with_data(open, want.format, text)??)),
        Kind::Rtf => ClipPart::Rtf(Redacted::new(open::with_data(open, want.format, text)??)),
        Kind::Image(codec) => ClipPart::Image {
            codec,
            bytes: Redacted::new(open::with_data(open, want.format, |b| image(codec, b))?),
        },
        Kind::Files => {
            let paths = open::with_data(open, want.format, hdrop::decode)??;
            ClipPart::Files(Redacted::new(Some(paths).filter(|p| !p.is_empty())?))
        }
    })
}

/// An image's bytes: a PNG up to its end chunk, as the clipboard's memory may run past it, and a DIB whole.
fn image(codec: ImageCodec, bytes: &[u8]) -> Vec<u8> {
    match codec {
        ImageCodec::Png => png_end(bytes).to_vec(),
        ImageCodec::Dib => bytes.to_vec(),
    }
}

/// The text on the open clipboard, or `None` when it holds none; only the start up to `max_chars` is read.
///
/// # Errors
/// `TooLong` past `max_chars` characters.
fn unicode(open: &Open, max_chars: usize) -> Result<Option<String>, ClipError> {
    let limit = max_chars.saturating_mul(UNITS_PER_CHAR).saturating_add(1);
    let text = open::with_data(open, u32::from(CF_UNICODETEXT.0), |bytes| {
        let units = bytes.as_chunks::<2>().0.iter().take(limit);
        let units = Zeroizing::new(units.map(|b| u16::from_ne_bytes(*b)).collect::<Vec<_>>());
        text_of(&units, max_chars)
    });
    match text {
        None => Ok(None),
        Some(None) => Err(ClipError::TooLong),
        Some(t) => Ok(t),
    }
}

/// The clipboard's text for Paste's take and the test tools, or `None` when it holds none; the caller wipes it. Past
/// `max_chars` characters only the start is read, and it is refused.
///
/// # Errors
/// `Busy` or `Refused` as `open::open` says, and `TooLong` past the cap.
pub fn read_text(wait: ClipWait, max_chars: usize) -> Result<Option<String>, ClipError> {
    unicode(&open::open(wait)?, max_chars)
}

/// The clipboard's text as `read_text` reads it, unless one of `marks` is on it, checked in the same open so no copy
/// slips in between.
///
/// # Errors
/// `Marked`, with nothing read, when a marker is there; otherwise as `read_text`.
pub(crate) fn unmarked_text(
    wait: ClipWait,
    max_chars: usize,
    marks: &Marks,
) -> Result<Option<String>, ClipError> {
    let open = open::open(wait)?;
    if marks.on(&open) {
        return Err(ClipError::Marked);
    }
    unicode(&open, max_chars)
}
