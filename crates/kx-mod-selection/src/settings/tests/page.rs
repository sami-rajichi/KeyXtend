//! The `[selection]` page file against the design's Selection helper rows and the owner's review.

use super::*;
use kx_module_api::page::{ChoiceSource, Section};
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's rows, in order; `keys` holds the four keycaps' switches on one row.
const MAIN: &[Expected<'static>] = &[(
    Section::Selection,
    &[
        "on",
        "keys",
        "copy",
        "cut",
        "paste",
        "translate",
        "caret_paste",
        "caret_s",
        "minimised",
        "translate_to",
        "translate_site",
    ],
)];
/// The owner's Hide picks, Ask before Translate again, which stays on its own question, and `translate_chars`, which
/// the design leaves out.
const ABSENT: [&str; 9] = [
    "look",
    "translate_ok",
    "translate_chars",
    "click_ms",
    "settle_ms",
    "read_ms",
    "looks_per_s",
    "consent_s",
    "edit_ms",
];

#[test]
fn page_rows_selection() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, &[], &ABSENT);
    page.assert_reach(&[reach("caret_s", &CARET_S)]);
}

#[test]
fn the_page_offers_its_sites_and_languages_each_by_its_own_name() {
    let offered = kx_module_api::Offered::of(&SPEC);
    let named = |source| -> Vec<(String, String)> {
        let list: &[kx_module_api::Offer] = offered.get(source);
        list.iter()
            .map(|o| (o.value.clone(), o.name.clone()))
            .collect()
    };
    let google = ("google".to_owned(), "Google Translate".to_owned());
    assert_eq!(named(ChoiceSource::Sites), [google]);
    let langs = named(ChoiceSource::Langs);
    let table = crate::langs::langs().unwrap();
    assert_eq!(langs.len(), table.iter().count());
    assert_eq!(langs[2], ("ar".to_owned(), "العربية".to_owned()));
    assert!(
        named(ChoiceSource::Themes).is_empty(),
        "the themes are not ours"
    );
}
