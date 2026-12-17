//! The few words before a box's caret, and whether they end with a text. Places count UTF-16 units, as macOS does.

use crate::ax::{Element, Table};
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldEnds, FieldError, FieldKind, last_words};
use kx_platform::field::{after_first, late};
use std::time::Instant;

/// At most `max_words` words before the caret of text box `el`, or before its selection, from at most `units` UTF-16
/// units; `None` when it has no caret.
pub(super) fn before(
    t: &Table,
    el: &Element,
    max_words: u8,
    units: u16,
    by: Instant,
) -> Result<Option<Redacted<String>>, FieldError> {
    late(by)?;
    let Some((at, _)) = el.range(t, &t.names.selection)? else {
        return Ok(None);
    };
    let from = at.saturating_sub(units.into());
    let Some(text) = part(t, el, from, at, by)? else {
        return Ok(None);
    };
    // A read that starts inside the text may start inside a word, which is then dropped.
    let whole = if from > 0 { after_first(&text) } else { &text };
    Ok(Some(Redacted::new(last_words(whole, max_words).to_owned())))
}

/// Whether the text before the caret of text box `el`, of `kind`, ends with `want`.
pub(super) fn ends(
    t: &Table,
    el: &Element,
    kind: FieldKind,
    want: &str,
    by: Instant,
) -> Result<FieldEnds, FieldError> {
    late(by)?;
    let Some((at, len)) = el.range(t, &t.names.selection)? else {
        return Ok(FieldEnds::new(kind, None));
    };
    if len > 0 {
        return Ok(FieldEnds::selection(kind));
    }
    let Some(from) = at.checked_sub(want.encode_utf16().count()) else {
        return Ok(FieldEnds::new(kind, Some(false)));
    };
    let text = part(t, el, from, at, by)?;
    Ok(FieldEnds::new(kind, text.map(|text| text.ends_with(want))))
}

/// The text of `el` from `from` up to `to`; nothing at all when they meet, which some apps refuse to read.
fn part(
    t: &Table,
    el: &Element,
    from: usize,
    to: usize,
    by: Instant,
) -> Result<Option<String>, FieldError> {
    if from == to {
        return Ok(Some(String::new()));
    }
    late(by)?;
    el.part(t, from, to - from)
}
