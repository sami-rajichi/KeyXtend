//! Sentences in parts: a name from a service's pages or a folder's path stays a part of its own, so the UI lays it out
//! apart in the UI's order, as ADR-0022 asks in place of bidi marks.

use super::I18n;
use super::compose::clean;
use super::keys::vars::{FREE, PATH};
use serde::Serialize;

/// What marks an own part while its text is filled: these around the value's name.
const OPEN: char = '\u{1}';
const SHUT: char = '\u{2}';

/// A sentence in parts: `own` parts are laid out apart; `text` is the whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Said {
    /// The whole sentence, as readers hear it.
    pub text: String,
    /// Its parts in reading order.
    pub parts: Vec<SaidPart>,
}

/// A part of a `Said`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SaidPart {
    /// Its words.
    pub text: String,
    /// It is not the language's own words, such as a service's name or a path, so it keeps its own order.
    pub own: bool,
}

impl I18n {
    /// The models folder's text `key`: its `path`, cleaned, as a part of its own, and its drive's `free` bytes.
    #[must_use]
    pub fn voice_folder(&self, key: &str, path: &str, free: u64) -> Said {
        let args = [(PATH, mark(PATH)), (FREE, self.voice_size(free))];
        let filled = self.voice_with(key, &args);
        said(&filled, &[(PATH.to_owned(), clean(path))])
    }
}

/// What stands for own part `name` while its text is filled.
pub(super) fn mark(name: &str) -> String {
    format!("{OPEN}{name}{SHUT}")
}

/// `filled` cut at each marked name of `names` into parts, the names in their own; the whole joined again.
pub(super) fn said(filled: &str, names: &[(String, String)]) -> Said {
    let mut parts = Vec::new();
    let mut rest = filled;
    while let Some(open) = rest.find(OPEN) {
        let after = &rest[open + OPEN.len_utf8()..];
        let Some(shut) = after.find(SHUT) else { break };
        let name = &after[..shut];
        push(&mut parts, &rest[..open], false);
        let own = names
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str());
        push(&mut parts, own.unwrap_or_default(), true);
        rest = &after[shut + SHUT.len_utf8()..];
    }
    push(&mut parts, rest, false);
    let text = parts.iter().map(|p| p.text.as_str()).collect();
    Said { text, parts }
}

/// Adds `text` as a part, unless it is empty.
fn push(parts: &mut Vec<SaidPart>, text: &str, own: bool) {
    if !text.is_empty() {
        parts.push(SaidPart {
            text: text.to_owned(),
            own,
        });
    }
}
