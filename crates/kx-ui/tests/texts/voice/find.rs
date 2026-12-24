//! The find row's and Compare's newer texts in each language (P13.5 design §5): the search hint, the chips, the
//! no-match lines naming the list's language with the typed text, the ticked count, and the intro that says ticked.

use crate::lang;
use kx_ui::i18n::keys::vars::{ALL, DEVICE, LANG, TICKED};
use kx_ui::i18n::keys::{
    VOICE_CHIP_ALL, VOICE_CHIP_PC, VOICE_FIND_CHIPS, VOICE_INTRO, VOICE_INTRO_FREE, VOICE_NO_MATCH,
    VOICE_NONE_HERE, VOICE_SEARCH, VOICE_TICKED_OF,
};

/// The texts' languages, in the order each table gives its words.
const TAGS: [&str; 3] = ["en", "fr", "ar"];
/// Each language's name as a sentence holds it.
const NAMED: [&str; 3] = ["English", "français", "العربية"];

#[test]
fn the_find_rows_hint_chips_and_their_group_name_read_as_the_mock_up_gives_them() {
    let table = [
        (
            VOICE_SEARCH,
            ["Search models", "Rechercher un modèle", "ابحث عن نموذج"],
        ),
        (VOICE_CHIP_ALL, ["All", "Tous", "الكل"]),
        (VOICE_CHIP_PC, ["This PC", "Ce PC", "هذا الكمبيوتر"]),
        (
            VOICE_FIND_CHIPS,
            [
                "Where the model runs",
                "Où le modèle s’exécute",
                "مكان تشغيل النموذج",
            ],
        ),
    ];
    for (key, words) in table {
        for (tag, word) in TAGS.into_iter().zip(words) {
            assert_eq!(lang(tag).text(key), word, "{tag} {key}");
        }
    }
}

#[test]
fn no_match_names_the_language_and_the_typed_text_and_none_here_the_language() {
    let matches = [
        "No model for English matches “granite”.",
        "Aucun modèle en français ne correspond à «\u{a0}granite\u{a0}».",
        "لا يوجد نموذج للغة العربية يطابق «granite».",
    ];
    let here = [
        "No model for English here.",
        "Aucun modèle en français ici.",
        "لا يوجد نموذج للغة العربية هنا.",
    ];
    for (((tag, name), matches), here) in TAGS.into_iter().zip(NAMED).zip(matches).zip(here) {
        let t = lang(tag);
        let named = [(LANG, name.to_owned())];
        assert_eq!(
            t.voice_typed(VOICE_NO_MATCH, &named, "granite").as_str(),
            matches
        );
        assert_eq!(t.voice_with(VOICE_NONE_HERE, &named), here);
    }
}

#[test]
fn a_key_no_language_has_shows_itself_without_the_typed_text() {
    let got = lang("en").voice_typed("voice.nowhere", &[], "zebra-quartz");
    assert_eq!(got.as_str(), "voice.nowhere");
}

#[test]
fn compare_counts_its_ticked_models_and_its_intro_says_ticked() {
    let device = [
        "Automatic (processor)",
        "Automatique (processeur)",
        "تلقائي (المعالج)",
    ];
    let ticked = [
        "Ticked models: 2 of 6 · Automatic (processor)",
        "Modèles cochés\u{a0}: 2 sur 6 · Automatique (processeur)",
        "النماذج المحدَّدة: 2 من 6 · تلقائي (المعالج)",
    ];
    let intro = [
        "Read this text aloud once. Each ticked model then writes it, one after another.",
        "Lisez ce texte à voix haute une fois. Chaque modèle coché l’écrit ensuite, l’un après l’autre.",
        "اقرأ هذا النص بصوت عالٍ مرة واحدة، ثم يكتبه كل نموذج محدَّد، واحدًا تلو الآخر.",
    ];
    let free = [
        "Say a few sentences aloud once. Each ticked model then writes them, one after another.",
        "Dites quelques phrases à voix haute une fois. Chaque modèle coché les écrit ensuite, l’un après l’autre.",
        "قل بضع جمل بصوت عالٍ مرة واحدة، ثم يكتبها كل نموذج محدَّد، واحدًا تلو الآخر.",
    ];
    for (i, tag) in TAGS.into_iter().enumerate() {
        let t = lang(tag);
        let args = [
            (TICKED, "2".to_owned()),
            (ALL, "6".to_owned()),
            (DEVICE, device[i].to_owned()),
        ];
        assert_eq!(t.voice_with(VOICE_TICKED_OF, &args), ticked[i], "{tag}");
        assert_eq!(
            (t.text(VOICE_INTRO), t.text(VOICE_INTRO_FREE)),
            (intro[i].into(), free[i].into())
        );
    }
}
