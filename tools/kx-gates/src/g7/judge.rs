//! G7's result line from its visits: the places that moved, the word held, the caret's stops and way, and the field's
//! place by its ink. It names ids and numbers, never typed text.

use kx_module_api::ports::{BASE_DPI, physical};
use serde_json::{Value, json};

use super::{Typed, Visit, caret, ink, places};
use crate::p13cfg::G7;

/// Why there is no ink to judge when no visit typed.
const UNTYPED: &str = "no visit typed the word";

/// The places that moved from the first visit in any later one, once each in `[g7] places`' order, with
/// `[g7] place_px` scaled to the largest DPI a visit was drawn at.
fn moved(g: &G7, visits: &[Visit]) -> Vec<String> {
    let dpi = visits.iter().map(|v| v.dpi).max().unwrap_or(BASE_DPI);
    let px = physical(f64::from(g.place_px), dpi).unsigned_abs();
    let Some((first, rest)) = visits.split_first() else {
        return Vec::new();
    };
    let each = |v: &Visit| places::moved(&g.places, &first.boxes, &v.boxes, px);
    let gone: Vec<Vec<String>> = rest.iter().map(each).collect();
    let any = |id: &&String| gone.iter().any(|ids| ids.contains(id));
    g.places.iter().filter(any).cloned().collect()
}

/// The result line: `typed_ok`'s exact text and the caret's stops cover the reading order, and the ink's gaps to the
/// field's designed start edge and its other edge cover the field's place.
pub fn judge(g: &G7, visits: &[Visit]) -> Value {
    let moved = moved(g, visits);
    let none = Typed {
        held: false,
        caret: Vec::new(),
        place: Err(UNTYPED.into()),
    };
    let typed = visits
        .iter()
        .find_map(|v| v.typed.as_ref())
        .unwrap_or(&none);
    let want = caret::expected(&g.word, &g.keys);
    let reads_rtl = caret::reads_rtl(&g.word, &g.keys, &typed.caret);
    let in_place = typed.place.as_ref().is_ok_and(|&p| ink::in_place(p));
    let read = typed.held && typed.caret == want && reads_rtl;
    let mut v = json!({
        "gate": "G7",
        "moved": moved,
        "typed_ok": typed.held,
        "caret": typed.caret,
        "want": want,
        "reads_rtl": reads_rtl,
        "field_in_place": in_place,
        "ink_gaps": typed.place.as_ref().ok(),
        "pass": moved.is_empty() && read && in_place,
    });
    if let Err(e) = &typed.place {
        v["ink_note"] = json!(e);
    }
    v
}
