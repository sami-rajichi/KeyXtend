//! Styles, choices from a source and toggles: how they parse, and the refusals each brings.

use super::*;

/// The Look, Languages, Clipboard and Selection rows that use a style, a source or toggles.
const STYLED: &str = r#"
[[rows]]
key = "theme"
kind = "choice"
section = "look"
order = 10
choices_from = "themes"
style = "cards"

[[rows]]
key = "mode"
kind = "choice"
section = "look"
order = 20
choices = ["light", "dark", "auto"]
style = "segments"

[[rows]]
key = "lang_key"
kind = "choice"
section = "languages"
order = 10
choices = ["carousel", "cycle", "list"]
style = "keys"

[[rows]]
key = "history_key"
kind = "switch"
section = "clipboard"
order = 40
style = "chord"

[[rows]]
key = "keys"
kind = "toggles"
section = "selection"
order = 20
keys = ["copy", "cut", "paste", "translate"]
under = "on"
"#;

#[test]
fn styles_sources_and_toggles_read_as_written() {
    let rows = Page::parse(STYLED).unwrap().rows;
    let styles: Vec<Option<Style>> = rows.iter().map(|r| r.style).collect();
    let want = [Style::Cards, Style::Segments, Style::Keys, Style::Chord].map(Some);
    assert_eq!(styles[..4], want);
    assert_eq!(styles[4], None, "toggles take no style");
    assert_eq!(
        rows[0].control,
        Control::Choice(Choices::From(ChoiceSource::Themes))
    );
    let keys = ["copy", "cut", "paste", "translate"]
        .map(String::from)
        .to_vec();
    assert_eq!(rows[4].control, Control::Toggles(keys));
    assert_eq!(rows[4].under.as_deref(), Some("on"));
}

#[test]
fn a_style_that_does_not_fit_the_kind_is_refused_as_the_file_spells_it() {
    let cases = [
        (
            "choice",
            "choices = [1]\nstyle = \"chord\"",
            "a choice row cannot be drawn as chord",
        ),
        (
            "switch",
            "style = \"cards\"",
            "a switch row cannot be drawn as cards",
        ),
        (
            "switch",
            "style = \"segments\"",
            "a switch row cannot be drawn as segments",
        ),
        (
            "chips",
            "choices = [1]\nstyle = \"keys\"",
            "a chips row takes no style",
        ),
    ];
    for (kind, rest, said) in cases {
        let why = refusal(&kind_with(kind, rest));
        assert!(why.contains(said), "{kind} {rest}: {why}");
    }
}

/// Takes every value.
fn any(_: &Value) -> bool {
    true
}

#[test]
fn a_toggle_flips_its_own_key_through_the_check() {
    let rows = Page::parse(STYLED).unwrap().rows;
    let keys = &rows[4];
    let values = table("copy = true\ncut = false\npaste = true\ntranslate = true\non = true");
    let off = Some(Value::Boolean(false));
    assert_eq!(keys.toggled(&values, "copy", any), off);
    assert_eq!(
        keys.toggled(&values, "cut", any),
        Some(Value::Boolean(true))
    );
    assert_eq!(keys.toggled(&values, "copy", |_| false), None, "refused");
    assert_eq!(
        keys.toggled(&values, "on", any),
        None,
        "not one of its keys"
    );
    assert_eq!(
        keys.toggled(&table("copy = 1"), "copy", any),
        None,
        "not a flag"
    );
    assert_eq!(
        keys.flipped(&values, any),
        None,
        "a toggles row flips by key"
    );
    assert_eq!(
        rows[3].toggled(&values, "copy", any),
        None,
        "only toggles toggle"
    );
}

#[test]
fn a_choice_from_a_source_waits_for_its_values() {
    let theme = &Page::parse(STYLED).unwrap().rows[0];
    let values = table("theme = \"native\"");
    assert_eq!(theme.moved(&values, true, any), None);
    assert!(!theme.is_custom(&Value::from("anything")));
    let mut filled = theme.clone();
    let themes = ["native", "et66", "dolch"].map(Value::from).to_vec();
    filled.control = Control::Choice(Choices::Listed(themes));
    assert_eq!(filled.moved(&values, true, any), Some(Value::from("et66")));
}

#[test]
fn a_choice_takes_its_values_listed_or_from_a_source_never_both() {
    let both = refusal(&kind_with(
        "choice",
        "choices = [1]\nchoices_from = \"themes\"",
    ));
    assert!(both.contains("not both"), "{both}");
    let neither = refusal(&kind_with("choice", "style = \"cards\""));
    assert!(neither.contains("choices_from"), "{neither}");
    let switch = refusal(&kind_with("switch", "choices_from = \"themes\""));
    assert!(switch.contains("takes no choices_from"), "{switch}");
}
