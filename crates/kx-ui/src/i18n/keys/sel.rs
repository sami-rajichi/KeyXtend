//! The selection strip's translation keys (P10): a keycap's word is `sel.` then its id, as in `sel.copy`, and its word
//! once it acted is `sel.done-` then its id, the match making every new chip name its id. Translate's target languages
//! are named by their code from the selection helper's `langs.toml` (P13).

use kx_module_api::ports::SelChip;

/// A keycap's word, which readers hear too: this, then its id.
pub const SEL_WORD: &str = "sel.";
/// A keycap's word once it acted, beside its tick: this, then its id.
pub const SEL_DONE: &str = "sel.done-";
/// The strip's name for readers.
pub const SEL_NAME: &str = "sel.name";
/// Translate's tip once a language is chosen: `$lang`, its name in the sentence.
pub const SEL_INTO: &str = "sel.into";
/// The variable naming the language in `SEL_INTO`.
pub const SEL_LANG_VAR: &str = "lang";
/// A Translate target's name by its code, as a Translate into row shows it.
pub const TARGET: &str = "target";
/// A Translate target's name by its code inside Translate's tip, as French writes it in lower case.
pub const TARGET_IN: &str = "target-in";

/// A keycap's id, which QML also picks its icon by and sends back on a click.
#[must_use]
pub const fn sel_chip_id(chip: SelChip) -> &'static str {
    match chip {
        SelChip::Copy => "copy",
        SelChip::Cut => "cut",
        SelChip::Paste => "paste",
        SelChip::Translate => "translate",
    }
}
