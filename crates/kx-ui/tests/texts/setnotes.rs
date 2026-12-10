//! Two Settings texts as the owner gave them (P13): the note a key brings up, as Settings works by clicking only, and
//! the word-actions switch's hint, which names the suggestions menu as its own button does.

use crate::lang;
use kx_ui::i18n::keys::{SET_CLICK_ONLY, WORDS_MENU};

/// The word-actions switch's id in Keyboard parts.
const WORD_MENU: &str = "word_menu";
/// The click-only note in English, French and Arabic.
const CLICK_ONLY: [(&str, &str); 3] = [
    (
        "en",
        "Settings works by clicking only: arrows, Enter and Esc do nothing.",
    ),
    (
        "fr",
        "Tout se fait au clic\u{a0}: flèches, Entrée et Échap sont sans effet ici.",
    ),
    (
        "ar",
        "تعمل الإعدادات بالنقر فقط، فلا أثر للأسهم ولا لمفتاحَي الإدخال وEsc.",
    ),
];
/// The word-actions switch's hint in English, French and Arabic.
const WORD_MENU_HINT: [(&str, &str); 3] = [
    (
        "en",
        "Hiding it also hides the suggestions menu, and leaves room for more word chips.",
    ),
    (
        "fr",
        "Le masquer cache aussi le menu des suggestions et libère de la place pour d’autres suggestions.",
    ),
    (
        "ar",
        "إخفاؤه يُخفي قائمة الاقتراحات أيضًا، ويترك مكانًا لاقتراحات أكثر.",
    ),
];

#[test]
fn the_click_only_note_reads_as_the_owner_gave_it() {
    for (tag, said) in CLICK_ONLY {
        assert_eq!(lang(tag).text(SET_CLICK_ONLY), said, "{tag}");
    }
}

#[test]
fn the_word_actions_hint_names_the_suggestions_menu_as_its_button_does() {
    for (tag, said) in WORD_MENU_HINT {
        let t = lang(tag);
        let (_, hint) = t.set_part(WORD_MENU);
        assert_eq!(hint, said, "{tag}");
        let menu = t.text(WORDS_MENU).to_lowercase();
        assert!(hint.to_lowercase().contains(&menu), "{tag}: {menu}");
    }
}
