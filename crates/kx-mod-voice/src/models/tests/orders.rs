//! The orders: each language's default, the owner's defaults heading the 2026-11-14 ranking, the general order for a
//! language without a list, a language no model knows, and the picks with their fallback to the default (plan edge
//! cases 18 and 19).

use super::*;
use kx_module_api::ports::Date;
use std::collections::{BTreeMap, BTreeSet};

/// The owner's default from Compare over the set texts (2026-12-12).
const NANO: &str = "cohere-2-nano-q8";
/// French's default, kept after Nano failed the owner's French check (2026-12-12), and the general order's second.
const PARAKEET: &str = "parakeet-v3-q8";

/// The ids of `ranked`'s rows, in order.
fn ids<'a>(ranked: &Ranked<'a>) -> Vec<&'a str> {
    ranked.rows.iter().map(|r| r.id.as_str()).collect()
}

/// The day of the ranking the orders keep below their head.
fn tested() -> Date {
    Date::new(2026, 11, 14).unwrap()
}

#[test]
fn the_defaults_are_nano_for_english_and_arabic_and_parakeet_for_french() {
    let t = shipped();
    for (lang, id) in [("en", NANO), ("fr", PARAKEET), ("ar", NANO)] {
        let ranked = t.order(lang);
        assert_eq!(ranked.first().map(|r| r.id.as_str()), Some(id), "{lang}");
        assert_eq!(
            t.default_for(lang).map(|r| r.id.as_str()),
            Some(id),
            "{lang}"
        );
        assert!(!ranked.untested, "{lang} has its own tested list");
        assert_eq!(ranked.tested, tested(), "{lang}");
    }
}

#[test]
fn nano_leads_every_language_it_knows_but_french_and_parakeet_leads_french_and_the_rest() {
    let t = shipped();
    let nano = row(NANO);
    assert_eq!(nano.langs.len(), 14);
    for lang in nano.langs.keys().filter(|l| *l != "fr") {
        assert_eq!(
            t.default_for(lang).map(|r| r.id.as_str()),
            Some(NANO),
            "{lang}"
        );
    }
    for lang in ["fr", "ru", "uk", "bg"] {
        assert_eq!(nano.code(lang).is_some(), lang == "fr", "{lang}");
        let first = t.default_for(lang).map(|r| r.id.as_str());
        assert_eq!(first, Some(PARAKEET), "{lang}");
    }
}

#[test]
fn each_tested_order_lists_exactly_the_rows_that_know_its_language() {
    let t = shipped();
    for lang in ["en", "fr", "ar"] {
        let mut listed = ids(&t.order(lang));
        let mut knowing: Vec<&str> = t
            .rows()
            .iter()
            .filter(|r| r.code(lang).is_some())
            .map(|r| r.id.as_str())
            .collect();
        listed.sort_unstable();
        knowing.sort_unstable();
        assert_eq!(listed, knowing, "{lang}");
    }
    assert_eq!(
        t.order("ar").rows.len(),
        8,
        "Parakeet, Canary and Nemotron know no Arabic"
    );
    assert_eq!(t.order("fr").rows.len(), 11, "every row knows French");
}

#[test]
fn nano_leads_but_in_french_and_the_rest_keep_their_2026_11_14_order() {
    let t = shipped();
    let (cohere, nano, nemotron) = ("cohere-2-q8", NANO, "nemotron-unified-0.6b-q8");
    let (small, turbo, large) = (
        "whisper-small-q5km",
        "whisper-turbo-q5km",
        "whisper-large-v3-q5km",
    );
    let (parakeet, canary) = (PARAKEET, "canary-v2-q8");
    let (qwen, qwen_big, rumble) = ("qwen3-0.6b-q8", "qwen3-1.7b-q8", "rumble-2-flash-q8");
    let en = [
        nano, parakeet, small, cohere, turbo, large, qwen_big, canary, qwen, rumble, nemotron,
    ];
    let fr = [
        parakeet, cohere, nano, turbo, canary, large, qwen, rumble, qwen_big, small, nemotron,
    ];
    let ar = [nano, cohere, large, turbo, qwen_big, small, qwen, rumble];
    let general = [
        nano, parakeet, cohere, turbo, canary, large, qwen_big, small, qwen, rumble, nemotron,
    ];
    assert_eq!(ids(&t.order("en")), en);
    assert_eq!(ids(&t.order("fr")), fr);
    assert_eq!(ids(&t.order("ar")), ar);
    assert_eq!(ids(&t.general()), general);
    let once: BTreeSet<&str> = general.into_iter().collect();
    let every: BTreeSet<&str> = t.rows().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(once, every, "the general order names every row once");
}

#[test]
fn every_language_a_model_knows_has_a_default_that_knows_it() {
    let t = shipped();
    let langs = t.langs();
    assert!(langs.len() > 100, "{}", langs.len());
    for lang in langs {
        let first = t.order(lang).first().unwrap();
        assert!(first.code(lang).is_some(), "{lang}");
    }
}

#[test]
fn a_language_without_a_list_takes_the_general_order_of_the_models_that_know_it() {
    let t = shipped();
    let general = ids(&t.general());
    for lang in ["de", "es", "tr", "ja", "haw", "nb", "fil", "yue"] {
        let ranked = t.order(lang);
        assert!(ranked.untested, "{lang} is marked untested");
        assert!(!ranked.rows.is_empty(), "{lang}");
        assert!(ranked.rows.iter().all(|r| r.code(lang).is_some()), "{lang}");
        let mut at = general.iter();
        assert!(
            ids(&ranked).iter().all(|id| at.any(|g| g == id)),
            "{lang} keeps the general order"
        );
        let knowing = t.rows().iter().filter(|r| r.code(lang).is_some()).count();
        assert_eq!(ranked.rows.len(), knowing, "{lang}");
    }
    assert_eq!(ids(&t.order("de"))[..3], [NANO, PARAKEET, "cohere-2-q8"]);
    assert_eq!(
        ids(&t.order("haw")),
        [
            "whisper-turbo-q5km",
            "whisper-large-v3-q5km",
            "whisper-small-q5km"
        ]
    );
    assert_eq!(
        ids(&t.order("yue")),
        [
            "whisper-turbo-q5km",
            "whisper-large-v3-q5km",
            "qwen3-1.7b-q8",
            "qwen3-0.6b-q8",
            "rumble-2-flash-q8"
        ]
    );
}

#[test]
fn a_language_no_model_knows_has_no_order_and_no_default() {
    let t = shipped();
    for lang in ["kl", "iu", ""] {
        assert!(t.order(lang).rows.is_empty(), "{lang:?}");
        assert!(t.default_for(lang).is_none(), "{lang:?}");
        assert!(t.used(lang, &BTreeMap::new()).is_none(), "{lang:?}");
    }
}

#[test]
fn a_pick_names_its_row_or_file_and_anything_else_takes_the_default() {
    let t = shipped();
    let picks = BTreeMap::from([
        ("fr".to_owned(), "canary-v2-q8".to_owned()),
        ("ar".to_owned(), "parakeet-v3-q8".to_owned()),
        ("en".to_owned(), "gone-model".to_owned()),
        ("de".to_owned(), "my-model.gguf".to_owned()),
    ]);
    let used = |lang: &str| t.used(lang, &picks);
    assert!(matches!(used("fr"), Some(Pick::Row(r)) if r.id == "canary-v2-q8"));
    assert!(
        matches!(used("ar"), Some(Pick::Row(r)) if r.id == NANO),
        "a row that knows no Arabic"
    );
    assert!(
        matches!(used("en"), Some(Pick::Row(r)) if r.id == NANO),
        "a row no longer in the table"
    );
    assert!(matches!(used("de"), Some(Pick::File("my-model.gguf"))));
    assert!(
        matches!(used("es"), Some(Pick::Row(r)) if r.id == NANO),
        "no pick"
    );
    assert!(t.pick("ar", "cohere-2-q8").is_some() && t.pick("ar", "canary-v2-q8").is_none());
    for bad in [
        "",
        "x.exe",
        r"a\b.gguf",
        "a/b.gguf",
        "C:b.gguf",
        "NUL.gguf",
        "COM¹.gguf",
        "conout$.bin",
        "a\u{200B}.gguf",
    ] {
        assert!(t.pick("fr", bad).is_none(), "{bad:?}");
    }
}
