//! A page file parses into rows, and refuses an unknown name or a row its kind cannot use.

use super::*;

/// One row of each kind, as an owner's file would hold them.
const GOOD: &str = r#"
[[rows]]
key = "on"
kind = "switch"
section = "predict"
order = 10

[[rows]]
key = "chips"
kind = "number"
section = "predict"
order = 20
step = 1
unit = "count"
under = "on"

[[rows]]
key = "limit_s"
kind = "number"
section = "scroll"
order = 30
steps = [0, 10, 30]
unit = "seconds_or_minutes"
never = true

[[rows]]
key = "size"
kind = "number"
section = "keyboard"
order = 10
step_key = "size_step"
unit = "factor_as_percent"

[[rows]]
key = "fast"
kind = "number"
section = "scroll"
order = 20
step = 0.5
unit = "count"
tie = "slow"

[[rows]]
key = "mode"
kind = "choice"
section = "look"
order = 20
choices = ["light", "dark", "auto"]

[[rows]]
key = "check_days"
kind = "chips"
section = "quickfill"
order = 40
advanced = true
choices = [1, 3, 7]
unit = "days"

[[rows]]
key = "key_apps"
kind = "list"
section = "keyboard"
order = 70
advanced = true
opens = "apps"

[[rows]]
key = "reset_size"
kind = "button"
section = "keyboard"
order = 15
action = "reset_size"

[[rows]]
key = "shortcut_pages"
kind = "page"
section = "keyboard"
order = 50
opens = "arrange"
"#;

#[test]
fn a_good_page_reads_each_kind_with_its_fields() {
    let rows = Page::parse(GOOD).unwrap().rows;
    let controls: Vec<&Control> = rows.iter().map(|r| &r.control).collect();
    let int = |i| Value::Integer(i);
    let number = |walk, unit, never| Control::Number { walk, unit, never };
    let want = [
        Control::Switch,
        number(Walk::Step(int(1)), Unit::Count, false),
        number(
            Walk::Steps(vec![int(0), int(10), int(30)]),
            Unit::SecondsOrMinutes,
            true,
        ),
        number(
            Walk::StepKey("size_step".into()),
            Unit::FactorAsPercent,
            false,
        ),
        number(Walk::Step(Value::Float(0.5)), Unit::Count, false),
        Control::Choice(Choices::Listed(
            ["light", "dark", "auto"].map(Value::from).to_vec(),
        )),
        Control::Chips {
            choices: vec![int(1), int(3), int(7)],
            unit: Some(Unit::Days),
        },
        Control::List(SubPage::Apps),
        Control::Button(Action::ResetSize),
        Control::Opens(SubPage::Arrange),
    ];
    assert_eq!(controls, want.iter().collect::<Vec<_>>());
}

#[test]
fn a_good_page_reads_each_rows_place_and_ties() {
    let rows = Page::parse(GOOD).unwrap().rows;
    let first = &rows[1];
    assert_eq!(
        (first.key.as_str(), first.section, first.order),
        ("chips", Section::Predict, 20)
    );
    assert_eq!(
        (first.advanced, first.under.as_deref(), first.tie.as_deref()),
        (false, Some("on"), None)
    );
    assert!(rows[6].advanced, "check_days sits on the Advanced page");
    assert_eq!(rows[4].tie.as_deref(), Some("slow"));
    let styles: Vec<Option<Style>> = rows.iter().map(|r| r.style).collect();
    assert_eq!(styles[5], Some(Style::Chevrons), "a choice's default style");
    let others = styles.iter().enumerate().filter(|&(i, _)| i != 5);
    assert!(others.clone().all(|(_, s)| s.is_none()), "{styles:?}");
}

#[test]
fn an_unknown_field_kind_section_act_sub_page_style_or_source_is_refused() {
    let base = "key = \"a\"\norder = 1\n";
    let cases = [
        "kind = \"switch\"\nsection = \"look\"\ncolour = 1",
        "kind = \"slider\"\nsection = \"look\"",
        "kind = \"switch\"\nsection = \"colours\"",
        "kind = \"button\"\nsection = \"look\"\naction = \"format_disk\"",
        "kind = \"page\"\nsection = \"look\"\nopens = \"secrets\"",
        "kind = \"choice\"\nsection = \"look\"\nchoices = [1]\nstyle = \"slider\"",
        "kind = \"choice\"\nsection = \"look\"\nchoices_from = \"wallpapers\"",
    ];
    for case in cases {
        let _ = refusal(&format!("{base}{case}"));
    }
}

#[test]
fn a_switch_over_two_words_reads_its_off_word_then_its_on_word() {
    let said = row(&kind_with("switch", "choices = [\"off\", \"on\"]"));
    let [off, on] = ["off", "on"].map(str::to_owned);
    assert_eq!(said.control, Control::Worded { off, on });
    let bad = [
        "choices = [\"on\"]",
        "choices = [\"off\", \"on\", \"ask\"]",
        "choices = [\"on\", \"on\"]",
        "choices = [0, 1]",
    ];
    for choices in bad {
        let why = refusal(&kind_with("switch", choices));
        assert!(why.contains("off word"), "{choices}: {why}");
    }
}

#[test]
fn a_missing_key_section_order_or_kind_is_refused() {
    let full = [
        "key = \"a\"",
        "kind = \"switch\"",
        "section = \"look\"",
        "order = 1",
    ];
    for left_out in 0..full.len() {
        let kept: Vec<&str> = (0..full.len())
            .filter(|&i| i != left_out)
            .map(|i| full[i])
            .collect();
        let _ = refusal(&kept.join("\n"));
    }
}

#[test]
fn a_row_without_what_its_kind_needs_is_refused_by_name() {
    let cases = [
        ("number", "step = 1", "unit"),
        ("number", "unit = \"count\"", "step"),
        ("choice", "", "choices"),
        ("chips", "unit = \"days\"", "choices"),
        ("page", "", "opens"),
        ("list", "", "opens"),
        ("button", "", "action"),
        ("toggles", "", "keys"),
    ];
    for (kind, rest, named) in cases {
        let why = refusal(&kind_with(kind, rest));
        assert!(why.contains(named), "{kind} without {named}: {why}");
        assert!(
            why.contains(&format!("a {kind} row")),
            "spelled as the file: {why}"
        );
    }
}

#[test]
fn a_field_another_kind_uses_is_refused_by_name_even_empty_or_false() {
    let cases = [
        ("switch", "choices = [1]", "choices"),
        ("switch", "choices = []", "choices"),
        ("choice", "choices = [\"x\"]\nunit = \"count\"", "unit"),
        ("choice", "choices = [\"x\"]\nsteps = []", "steps"),
        ("button", "action = \"backup\"\nopens = \"apps\"", "opens"),
        ("page", "opens = \"parts\"\nnever = true", "never"),
        ("page", "opens = \"parts\"\nnever = false", "never"),
        ("chips", "choices = [1]\nstep = 1", "step"),
        (
            "number",
            "unit = \"count\"\nstep = 1\nstyle = \"chevrons\"",
            "style",
        ),
        ("toggles", "keys = [\"a\"]\nchoices = [1]", "choices"),
    ];
    for (kind, rest, named) in cases {
        let why = refusal(&kind_with(kind, rest));
        assert!(why.contains(named), "{kind} with {named}: {why}");
        assert!(
            why.contains(&format!("a {kind} row")),
            "spelled as the file: {why}"
        );
    }
}

#[test]
fn a_number_takes_exactly_one_walk_and_a_sound_one() {
    let unit = "unit = \"count\"\n";
    let bad = [
        "step = 1\nsteps = [1, 2]",
        "step = 1\nstep_key = \"size_step\"",
        "steps = [1, 2]\nstep_key = \"size_step\"",
        "steps = [1, 3, 2]",
        "steps = [1, 1]",
        "steps = [1, \"two\"]",
        "step = 0",
        "step = -1",
        "step = \"one\"",
        "steps = []",
        "steps = []\nstep = 1",
    ];
    for walk in bad {
        let _ = refusal(&kind_with("number", &format!("{unit}{walk}")));
    }
    let floats = row(&kind_with(
        "number",
        &format!("{unit}steps = [0.5, 1, 2.5]"),
    ));
    assert!(matches!(floats.control, Control::Number { walk: Walk::Steps(s), .. } if s.len() == 3));
}

#[test]
fn a_repeated_or_empty_list_of_choices_or_keys_is_refused() {
    let cases = [
        ("choice", "choices = [\"a\", \"b\", \"a\"]", "repeat"),
        ("chips", "choices = [1, 1]", "repeat"),
        ("toggles", "keys = [\"cut\", \"cut\"]", "repeat"),
        ("choice", "choices = []", "empty"),
        ("chips", "choices = []", "empty"),
        ("toggles", "keys = []", "empty"),
    ];
    for (kind, rest, why) in cases {
        let said = refusal(&kind_with(kind, rest));
        assert!(said.contains(why), "{kind} {rest}: {said}");
    }
}
