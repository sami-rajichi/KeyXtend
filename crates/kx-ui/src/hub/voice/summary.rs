//! Compare's Summary as QML reads it (Compare texts design, decision 3): each model's words wrong over its texts, its
//! mean wait and largest memory, with the texts it read under its name, best first, then what Compare keeps; one line
//! when none read. Back returns to Compare.

use super::lists::compare_page;
use super::panel::{Cx, Page, Sheet};
use super::parts::word;
use crate::I18n;
use crate::i18n::clean;
use crate::i18n::keys::vars::{ALL, READ, WORDS, WRONG};
use crate::i18n::keys::{
    VOICE_COL, VOICE_COLS, VOICE_KEPT, VOICE_SUMMARY_NONE, VOICE_TEXTS_COL, VOICE_TEXTS_OF,
    VOICE_WRONG_OF, panel_button_id,
};
use kx_module_api::ports::{PanelButton, SummaryRow};
use serde::Serialize;

/// A model's row: its name with the texts it read under it, then its numbers.
#[derive(Serialize)]
pub(super) struct SummaryView {
    name: String,
    texts: String,
    wrong: String,
    wait: String,
    memory: String,
}

/// The Summary of `rows`, the shown page, under the results' heads with texts read under the model's.
pub(super) fn page(cx: &Cx<'_>, rows: &[SummaryRow]) -> Page {
    let t = cx.t;
    let head = VOICE_COLS.map(|c| t.text(&format!("{VOICE_COL}{c}")));
    let sheet = Sheet::Summary {
        head: head.into(),
        under: t.text(&format!("{VOICE_COL}{VOICE_TEXTS_COL}")),
        rows: rows.iter().map(|r| row(t, r)).collect(),
        empty: rows.is_empty().then(|| t.text(VOICE_SUMMARY_NONE)),
    };
    let mut page = compare_page(cx, cx.for_lang(), sheet);
    page.title = t.text(&word(panel_button_id(PanelButton::Summary)));
    page.line = Some(t.text(VOICE_KEPT));
    page
}

/// A model's numbers over its texts, worded as the results' are.
fn row(t: &I18n, r: &SummaryRow) -> SummaryView {
    let wrong = [(WRONG, r.wrong.to_string()), (WORDS, r.words.to_string())];
    let texts = [(READ, r.read.to_string()), (ALL, r.of.to_string())];
    SummaryView {
        name: clean(r.name.expose()),
        texts: t.voice_with(VOICE_TEXTS_OF, &texts),
        wrong: t.voice_with(VOICE_WRONG_OF, &wrong),
        wait: t.voice_secs(r.wait_ms),
        memory: t.voice_memory(r.mb),
    }
}
