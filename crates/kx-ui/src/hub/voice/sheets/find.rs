//! The find row as QML reads it (P13.5 design §5), on Models and Compare: the search line with its text, caret and
//! hint, the chips with the chosen one's place, and the line where no model shows, naming the list's language. The
//! typed text is wiped on drop, and it reaches only the line and the no-match line.

use super::super::acts::CHIP;
use super::super::cloud;
use super::super::panel::Cx;
use super::super::parts::Button;
use crate::hub::wiped;
use crate::i18n::clean;
use crate::i18n::keys::vars::LANG;
use crate::i18n::keys::{
    VOICE_CHIP_ALL, VOICE_CHIP_PC, VOICE_FIND_CHIPS, VOICE_NO_MATCH, VOICE_NONE_HERE, VOICE_SEARCH,
    cloud_line_id,
};
use kx_module_api::ports::{CloudLine, FindRow, ModelChip};
use kx_module_api::{Zeroizing, is_arabic, is_rtl};
use serde::Serialize;

/// The find row: its line's id, the chips' group name, the hint, the line, its caret, whether it takes the letters,
/// the chips with the chosen one's place, and the no-match line.
#[derive(Serialize)]
pub(in crate::hub::voice) struct FindView {
    id: &'static str,
    name: String,
    hint: String,
    said: Said,
    caret: u32,
    aimed: bool,
    chips: Vec<Button>,
    chip: u8,
    #[serde(serialize_with = "wiped::maybe_text")]
    none: Option<Zeroizing<String>>,
}

/// The search line's text, with its reading direction and font.
#[derive(Serialize)]
struct Said {
    #[serde(serialize_with = "wiped::text")]
    text: Zeroizing<String>,
    rtl: bool,
    arabic: bool,
}

/// Find row `f` over a list whose shown page is `empty`, boxed as a page holds it.
pub(in crate::hub::voice) fn of(cx: &Cx<'_>, f: &FindRow, empty: bool) -> Box<FindView> {
    let t = cx.t;
    let text = Zeroizing::new(clean(f.text.expose()));
    let chips = f.chips.iter().zip(0..);
    let chips = chips.map(|(c, at)| Button::new(CHIP, "", at, label(cx, c)));
    Box::new(FindView {
        id: cloud_line_id(CloudLine::Find),
        name: t.text(VOICE_FIND_CHIPS),
        hint: t.text(VOICE_SEARCH),
        said: Said {
            rtl: is_rtl(&text),
            arabic: is_arabic(&text),
            text,
        },
        caret: *f.caret.expose(),
        aimed: f.aimed,
        chips: chips.collect(),
        chip: f.chip,
        none: hole(cx, f, empty),
    })
}

/// Chip `c`'s label: All and This PC in the user's words, a service by its shown name.
fn label(cx: &Cx<'_>, c: &ModelChip) -> String {
    match c {
        ModelChip::All => cx.t.text(VOICE_CHIP_ALL),
        ModelChip::Local => cx.t.text(VOICE_CHIP_PC),
        ModelChip::Service(name) => cloud::service(cx.t, name),
    }
}

/// The line where no model shows: the search's own when it matches nothing, else none here on an `empty` page.
fn hole(cx: &Cx<'_>, f: &FindRow, empty: bool) -> Option<Zeroizing<String>> {
    let lang = [(LANG, cx.lang())];
    if f.none {
        return Some(cx.t.voice_typed(VOICE_NO_MATCH, &lang, f.text.expose()));
    }
    empty.then(|| Zeroizing::new(cx.t.voice_with(VOICE_NONE_HERE, &lang)))
}
