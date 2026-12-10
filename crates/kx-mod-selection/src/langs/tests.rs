//! The language table: the mock-up's targets but Hebrew, in its order, each code once and resolved through the site's
//! own rules, and every fault refused with its error, never a panic.

use super::*;
use crate::link::{sites, tag_ok};

/// The mock-up's targets in its order (design/settings-data.js TLANGS), without Hebrew.
const MOCK_UP: [&str; 21] = [
    "en", "fr", "ar", "de", "es", "it", "pt", "nl", "tr", "pl", "ru", "uk", "el", "fa", "ur", "hi",
    "zh", "ja", "ko", "id", "sv",
];

#[test]
fn the_shipped_table_lists_the_mock_ups_languages_in_its_order_each_named_in_itself() {
    let table = langs().unwrap();
    let codes: Vec<&str> = table.iter().map(|l| l.code.as_str()).collect();
    assert_eq!(codes, MOCK_UP);
    let named = |code: &str| table.get(code).map(|l| l.name.as_str());
    assert_eq!(named("fr"), Some("Français"));
    assert_eq!(named("ar"), Some("العربية"));
    assert_eq!(named("zh"), Some("中文"));
    assert!(table.iter().all(|l| !l.name.trim().is_empty()));
}

#[test]
fn every_code_is_listed_once_and_found_in_any_letter_case() {
    let table = langs().unwrap();
    for (at, lang) in table.iter().enumerate() {
        let twice = table
            .iter()
            .skip(at + 1)
            .any(|l| l.code.eq_ignore_ascii_case(&lang.code));
        assert!(!twice, "{} twice", lang.code);
    }
    assert_eq!(table.get("AR").map(|l| l.code.as_str()), Some("ar"));
    assert!(table.get("xx").is_none());
}

#[test]
fn every_code_resolves_through_the_sites_rules_to_its_own_language_and_chinese_to_simplified() {
    let site = sites().unwrap().first().unwrap();
    for lang in langs().unwrap().iter() {
        let code = site.target(&lang.code);
        assert!(tag_ok(&code), "{}: {code}", lang.code);
        let own = code.split('-').next().unwrap_or_default();
        assert!(
            own.eq_ignore_ascii_case(&lang.code),
            "{} became {code}",
            lang.code
        );
    }
    assert_eq!(site.target("zh"), "zh-CN");
}

#[test]
fn a_table_with_no_language_a_bad_or_repeated_code_or_a_blank_name_is_refused() {
    let one =
        |code: &str, name: &str| format!("langs = [{{ code = \"{code}\", name = \"{name}\" }}]");
    assert_eq!(Langs::parse("langs = []"), Err(LangError::Empty));
    assert!(matches!(
        Langs::parse("langs = 3"),
        Err(LangError::Parse(_))
    ));
    assert_eq!(Langs::parse(&one("e n", "English")), Err(LangError::Code));
    assert_eq!(Langs::parse(&one("", "English")), Err(LangError::Code));
    assert_eq!(Langs::parse(&one("en", " ")), Err(LangError::Name));
    let twice = "langs = [{ code = \"en\", name = \"A\" }, { code = \"EN\", name = \"B\" }]";
    assert_eq!(Langs::parse(twice), Err(LangError::Code));
    assert!(Langs::parse(&one("pt-BR", "Português")).is_ok());
}
