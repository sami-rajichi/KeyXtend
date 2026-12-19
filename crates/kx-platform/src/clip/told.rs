//! What a look at the clipboard tells, and the text a take is given, shared by every adapter that reads bytes.

use super::Found;
use kx_module_api::ports::{AppRef, ClipError, ClipNote};
use kx_module_api::{Redacted, Secret, Zeroizing};

/// The most bytes one character takes in UTF-8.
const PER_CHAR: u64 = 4;

/// Which write sets the clipboard, so it carries that write's marks.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Write {
    /// `ClipboardWriter::write`: the token and what keeps it out of histories.
    Hidden,
    /// `ClipboardWriter::write_lent`: those and our lent mark.
    Lent,
    /// `ClipboardWriter::write_kept`: neither, so histories keep it.
    Kept,
}

/// The note of a copy by `app` that `gather` answered `found` for: too big with its bytes, cleared when only a blank
/// text was there, else the copy.
#[must_use]
pub fn told(found: Result<Found, u64>, app: Option<AppRef>) -> ClipNote {
    match found {
        Err(bytes) => ClipNote::TooBig { app, bytes },
        Ok(found) if found.parts.is_empty() && found.blanked => ClipNote::Cleared { app },
        Ok(found) => ClipNote::Copied {
            parts: found.parts,
            app,
        },
    }
}

/// The text in UTF-8 `bytes` before a closing NUL, which some apps add; `None` when nothing is left.
#[must_use]
pub fn text(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().rposition(|&b| b != 0)? + 1;
    Some(String::from_utf8_lossy(&bytes[..end]).into_owned())
}

/// The most bytes a text of `max_chars` characters can take.
#[must_use]
pub fn most_bytes(max_chars: usize) -> u64 {
    u64::try_from(max_chars).map_or(u64::MAX, |n| n.saturating_mul(PER_CHAR))
}

/// The text in `bytes` as a secret; `None` when there is none.
///
/// # Errors
/// `TooLong` past `max_chars` characters.
pub fn capped(bytes: &[u8], max_chars: usize) -> Result<Option<Secret>, ClipError> {
    let Some(text) = text(bytes).map(Zeroizing::new) else {
        return Ok(None);
    };
    if text.chars().count() > max_chars {
        return Err(ClipError::TooLong);
    }
    Ok(Some(Redacted::new(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::ClipPart;

    /// The note of a look that found `parts`, and a blank text when `blanked`.
    fn note(parts: Vec<ClipPart>, blanked: bool) -> ClipNote {
        told(Ok(Found { parts, blanked }), None)
    }

    #[test]
    fn a_look_tells_a_copy_a_clear_or_one_past_the_cap() {
        let part = || vec![ClipPart::Text(Redacted::new("a".to_owned()))];
        let copy = |parts| ClipNote::Copied { parts, app: None };
        assert_eq!(note(part(), true), copy(part()));
        assert_eq!(note(Vec::new(), false), copy(Vec::new()));
        let clear = ClipNote::Cleared { app: None };
        assert_eq!(note(Vec::new(), true), clear, "blanks alone");
        let big = ClipNote::TooBig {
            app: None,
            bytes: 9,
        };
        assert_eq!(told(Err(9), None), big);
    }

    #[test]
    fn a_text_ends_before_its_closing_nul() {
        assert_eq!(text("été\0\0".as_bytes()).as_deref(), Some("été"));
        assert_eq!(text(b"\0"), None);
        assert_eq!(text(b""), None);
    }

    #[test]
    fn a_text_is_counted_in_characters_and_refused_past_the_cap() {
        let arabic = "سلام".as_bytes();
        assert!(u64::try_from(arabic.len()).unwrap() <= most_bytes(4));
        let read = capped(arabic, 4).unwrap().unwrap();
        assert_eq!(read.expose().as_str(), "سلام");
        assert_eq!(capped(arabic, 3).unwrap_err(), ClipError::TooLong);
        assert!(capped(b"\0", 3).unwrap().is_none());
        assert_eq!(most_bytes(usize::MAX), u64::MAX);
    }
}
