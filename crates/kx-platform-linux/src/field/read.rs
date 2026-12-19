//! The few words before a box's caret, and whether they end with a text. Places count characters, as AT-SPI does.

use crate::a11y::{Node, Tree};
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldEnds, FieldError, FieldKind, last_words};
use kx_platform::field::{after_first, late};
use std::time::Instant;

/// At most `max_words` words before the caret of text box `node`, or before its selection, from at most `chars`
/// characters; `None` when it has no caret.
pub(super) fn before(
    tree: &Tree,
    node: &Node,
    max_words: u8,
    chars: u16,
    by: Instant,
) -> Result<Option<Redacted<String>>, FieldError> {
    late(by)?;
    let at = match tree.selection(node)? {
        Some((start, _)) => Some(start),
        None => tree.caret(node)?,
    };
    let Some(at) = at else {
        return Ok(None);
    };
    let from = at.saturating_sub(chars.into()).max(0);
    late(by)?;
    let text = tree.read(node, from, at)?;
    // A read that starts inside the text may start inside a word, which is then dropped.
    let whole = if from > 0 { after_first(&text) } else { &text };
    Ok(Some(Redacted::new(last_words(whole, max_words).to_owned())))
}

/// Whether the text before the caret of text box `node`, of `kind`, ends with `want`.
pub(super) fn ends(
    tree: &Tree,
    node: &Node,
    kind: FieldKind,
    want: &str,
    by: Instant,
) -> Result<FieldEnds, FieldError> {
    late(by)?;
    if tree.selection(node)?.is_some() {
        return Ok(FieldEnds::selection(kind));
    }
    let Some(at) = tree.caret(node)? else {
        return Ok(FieldEnds::new(kind, None));
    };
    let back = i32::try_from(want.chars().count()).unwrap_or(i32::MAX);
    if back > at {
        return Ok(FieldEnds::new(kind, Some(false)));
    }
    late(by)?;
    let text = tree.read(node, at - back, at)?;
    Ok(FieldEnds::new(kind, Some(text.ends_with(want))))
}
