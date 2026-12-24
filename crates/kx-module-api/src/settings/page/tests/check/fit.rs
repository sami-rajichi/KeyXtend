//! Row data against the default: kinds, step types, choices that would read as Custom, and the settings lists,
//! sub-pages and toggles name.

use super::*;

#[test]
fn a_kind_that_does_not_fit_its_default_is_refused() {
    refused_for(&[&fields("caret_s", "switch", "")], "caret_s");
    refused_for(&[&fields("look", "number", "")], "look");
    refused_for(&[&fields("caret_s", "chips", "")], "caret_s");
    refused_for(
        &[&fields("caret_s", "number", "under = \"look\"")],
        "caret_s",
    );
}

#[test]
fn a_step_of_another_type_than_the_default_is_refused() {
    let walk = |key: &str, walk: &str| fields(key, "number", "").replace("step = 1", walk);
    let cases = [
        walk("caret_s", "step = 0.5"),
        walk("size", "step = 1"),
        walk("caret_s", "steps = [1, 2.5]"),
        walk("size", "steps = [1, 2]"),
        walk("caret_s", "step_key = \"size_step\""),
    ];
    for case in &cases {
        let refused = checked(&[case]);
        let said = matches!(&refused, Err(SettingsError::Invalid(why)) if why.contains("type"));
        assert!(said, "{case}: {refused:?}");
    }
    assert_eq!(checked(&[&walk("size", "steps = [0.8, 1.0, 1.5]")]), Ok(()));
}

#[test]
fn a_default_that_reads_as_custom_is_refused_as_a_typo() {
    let typo = fields("look", "choice", "").replace("\"both\"", "\"bothh\"");
    refused_for(&[&typo], "look");
    let days = fields("check_days", "chips", "").replace("[1, 3, 7]", "[1, 3, 5]");
    refused_for(&[&days], "check_days");
}

#[test]
fn a_switch_over_two_words_needs_a_word_for_its_default() {
    let words = "choices = [\"off\", \"on\"]";
    assert_eq!(checked(&[&fields("look", "switch", words)]), Ok(()));
    refused_for(&[&fields("caret_s", "switch", words)], "caret_s");
    refused_for(&[&fields("on", "switch", words)], "on");
    refused_for(&[&fields("gone", "switch", words)], "gone");
}

/// A page file cannot hold the same word twice; a page built in code could.
#[test]
fn a_switch_over_one_word_twice_never_turns_and_is_refused() {
    let words = "choices = [\"off\", \"on\"]";
    let mut page = page(&[&fields("look", "switch", words)]);
    let (off, on) = ("on".to_owned(), "on".to_owned());
    page.rows[0].control = Control::Worded { off, on };
    let refused = page.check(&table(DEFAULTS));
    assert!(matches!(refused, Err(SettingsError::Invalid(why)) if why.contains("look")));
}

#[test]
fn a_choice_from_a_source_needs_its_setting() {
    let theme = "key = \"theme\"\nkind = \"choice\"\nchoices_from = \"themes\"";
    assert_eq!(checked(&[theme]), Ok(()));
    refused_for(&[&theme.replace("\"theme\"", "\"skin\"")], "skin");
}

#[test]
fn a_list_or_a_sub_page_that_edits_one_setting_names_it() {
    let opens = |key: &str, kind: &str, sub: &str| {
        format!("key = \"{key}\"\nkind = \"{kind}\"\nopens = \"{sub}\"")
    };
    let named = [
        opens("key_apps", "list", "apps"),
        opens("shortcut_pages", "page", "arrange"),
        opens("translate_to", "page", "translate"),
        opens("side", "page", "parts"),
        opens("features", "page", "features"),
    ];
    let named: Vec<&str> = named.iter().map(String::as_str).collect();
    assert_eq!(checked(&named), Ok(()));
    refused_for(&[&opens("apps", "list", "apps")], "apps");
    refused_for(&[&opens("arrange", "page", "arrange")], "arrange");
    refused_for(&[&opens("parts", "page", "parts")], "parts");
    refused_for(&[&opens("size", "page", "parts")], "size");
    refused_for(
        &[&opens("translate_into", "page", "translate")],
        "translate_into",
    );
}

#[test]
fn each_toggle_must_be_a_switch() {
    refused_for(
        &[&fields("keys", "toggles", "keys = [\"copy\", \"gone\"]")],
        "gone",
    );
    refused_for(
        &[&fields("keys", "toggles", "keys = [\"caret_s\"]")],
        "caret_s",
    );
}
