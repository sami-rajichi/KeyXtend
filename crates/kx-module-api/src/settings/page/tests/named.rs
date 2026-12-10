//! A choice names the values that are no word, so the window's texts and the owner's file share one spelling; a button
//! names the setting it puts back to its default.

use super::*;

#[test]
fn a_choice_names_each_listed_value_in_order() {
    let named = row(&kind_with(
        "choice",
        "choices = [\"\", \"---\"]\nnames = [\"none\", \"dashes\"]",
    ));
    assert_eq!(named.names, ["none", "dashes"]);
    let plain = row(&kind_with("choice", "choices = [\"auto\"]"));
    assert!(plain.names.is_empty(), "a word names its own text");
}

#[test]
fn names_that_do_not_match_the_choices_one_for_one_are_refused() {
    let cases = [
        (
            "choice",
            "choices = [\"\", \"---\"]\nnames = [\"none\"]",
            "one name",
        ),
        ("choice", "choices = [\"\"]\nnames = [\"\"]", "empty"),
        (
            "choice",
            "choices = [\"\", \" \"]\nnames = [\"x\", \"x\"]",
            "repeat",
        ),
        (
            "choice",
            "choices_from = \"themes\"\nnames = [\"x\"]",
            "listed",
        ),
        ("chips", "choices = [1]\nnames = [\"one\"]", "names"),
    ];
    for (kind, rest, why) in cases {
        let said = refusal(&kind_with(kind, rest));
        assert!(said.contains(why), "{kind} {rest}: {said}");
    }
}

#[test]
fn a_button_names_the_setting_it_resets_and_only_a_button_does() {
    let button = row(&kind_with(
        "button",
        "action = \"reset_size\"\nresets = \"size\"",
    ));
    assert_eq!(button.resets.as_deref(), Some("size"));
    let plain = row(&kind_with("button", "action = \"backup\""));
    assert_eq!(plain.resets, None);
    let said = refusal(&kind_with("switch", "resets = \"size\""));
    assert!(said.contains("resets"), "{said}");
}

#[test]
fn a_reset_that_is_not_a_setting_is_refused_by_the_check() {
    let page = Page::parse(&format!(
        "[[rows]]\n{}",
        kind_with("button", "action = \"reset_size\"\nresets = \"size\"")
    ))
    .unwrap();
    assert!(page.check(&table("size = 1.0")).is_ok());
    let refused = page.check(&table("other = 1.0"));
    let named = matches!(&refused, Err(SettingsError::Invalid(why)) if why.contains("resets"));
    assert!(named, "{refused:?}");
}
