//! A bad short name drops alone and is named by its code only; a kept one loses its hidden marks, and harakat add no
//! letter (edge case 18).

use super::super::{LayoutsSettings, MAX_SHORT_LETTERS};
use std::collections::BTreeMap;

/// Settings whose `short` map holds `pairs`.
fn with(pairs: &[(&str, &str)]) -> LayoutsSettings {
    let short: BTreeMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    LayoutsSettings { short }
}

/// `pairs` after `drop_bad`, with what it named.
fn dropped(pairs: &[(&str, &str)]) -> (Vec<(String, String)>, Vec<String>) {
    let mut s = with(pairs);
    let named = s.drop_bad();
    (s.short.into_iter().collect(), named)
}

/// `(code, name)` pairs as owned strings.
fn kept(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[test]
fn harakat_shadda_and_the_superscript_alef_add_no_letter() {
    for name in ["عَرَب", "عَرَبِيّ", "هٰذا", "ع".repeat(MAX_SHORT_LETTERS).as_str()]
    {
        assert_eq!(
            dropped(&[("ar", name)]),
            (kept(&[("ar", name)]), vec![]),
            "{name}"
        );
    }
}

#[test]
fn five_base_letters_drop_alone_and_only_the_code_is_named() {
    let five = "ع".repeat(MAX_SHORT_LETTERS + 1);
    let got = dropped(&[("ar", &five), ("fa", "ف"), ("en", "EN")]);
    assert_eq!(
        got,
        (
            kept(&[("en", "EN"), ("fa", "ف")]),
            vec!["short.ar".to_owned()]
        )
    );
}

#[test]
fn a_blank_name_or_one_of_hidden_marks_alone_drops() {
    for blank in ["", " ", "\t", "\u{200f}", "\u{2068}\u{2069}", "\u{feff} "] {
        let got = dropped(&[("ar", blank), ("fr", "Fr")]);
        assert_eq!(
            got,
            (kept(&[("fr", "Fr")]), vec!["short.ar".to_owned()]),
            "{blank:?}"
        );
    }
}

#[test]
fn a_bad_key_drops_alone_named_by_its_code_or_by_the_section() {
    let named = |key: &str| dropped(&[(key, "x"), ("fr", "Fr")]);
    for (key, said) in [
        ("ar-tn", "short.ar-tn"),
        ("abcd", "short.abcd"),
        ("con", "short"),
    ] {
        assert_eq!(
            named(key),
            (kept(&[("fr", "Fr")]), vec![said.to_owned()]),
            "{key}"
        );
    }
    for odd in ["", "AR", " ar", "ع", "a\u{202e}r"] {
        assert_eq!(named(odd).1, ["short"], "{odd:?}");
    }
}

#[test]
fn a_kept_name_loses_its_hidden_marks_and_a_second_read_drops_nothing() {
    let mut s = with(&[("ar", "\u{2067}ع\u{2069}"), ("fr", "\u{200e}Fr")]);
    assert_eq!(s.drop_bad(), [""; 0]);
    assert_eq!(s.short, with(&[("ar", "ع"), ("fr", "Fr")]).short);
    assert_eq!(s.drop_bad(), [""; 0]);
}
