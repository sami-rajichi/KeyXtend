//! The footer's notes: the page's own, and the one a key brings up, as Settings works by clicking only.

use crate::I18n;
use crate::i18n::keys::{SET_APPLIES, SET_CLICK_ONLY, SET_NEWER};
use serde::Serialize;

/// The notes as QML reads them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Notes {
    note: String,
    click_only: String,
}

/// The notes in `t`'s language: a page's own `note`, else that changes apply at once, or the newer version's when the
/// page is `read_only`.
pub(super) fn notes(t: &I18n, note: Option<String>, read_only: bool) -> Notes {
    let fixed = || t.text(if read_only { SET_NEWER } else { SET_APPLIES });
    Notes {
        note: note.filter(|_| !read_only).unwrap_or_else(fixed),
        click_only: t.text(SET_CLICK_ONLY),
    }
}
