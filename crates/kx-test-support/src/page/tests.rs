use super::*;

/// The demo owner's speeds.
const SPEED: RangeInclusive<i64> = 1..=10;

/// The demo page's main rows by section, in order.
const MAIN: &[Expected<'static>] = &[(Section::Look, &["on"]), (Section::Sounds, &["speed"])];
/// The demo page's Advanced rows by section.
const ADVANCED: &[Expected<'static>] = &[(Section::Look, &["look"])];

/// A demo owner's check: `speed` within `SPEED`, `look` one of two words.
fn check(table: &Table) -> Result<(), SettingsError> {
    let speed = table.get("speed").and_then(Value::as_integer);
    let look = table.get("look").and_then(Value::as_str);
    let fits = speed.is_some_and(|s| SPEED.contains(&s)) && matches!(look, Some("both" | "icons"));
    if fits {
        Ok(())
    } else {
        Err(SettingsError::Invalid("out of range".into()))
    }
}

/// A demo owner with `page`; `hidden` is never shown.
fn spec(page: &'static str) -> SettingsSpec {
    SettingsSpec {
        version: 1,
        defaults: "on = true\nspeed = 3\nlook = \"both\"\nhidden = 1\n",
        migrations: &[],
        validate: check,
        page,
        live: false,
        offers: None,
    }
}

const PAGE: &str = r#"
[[rows]]
key = "look"
kind = "choice"
section = "look"
order = 30
choices = ["both", "icons"]
advanced = true

[[rows]]
key = "speed"
kind = "number"
section = "sounds"
order = 20
unit = "count"
step = 2
under = "on"

[[rows]]
key = "on"
kind = "switch"
section = "look"
order = 10
"#;

/// The demo page with its speed on the About page.
const ABOUT: &str = r#"
[[rows]]
key = "speed"
kind = "number"
section = "sounds"
order = 20
unit = "count"
step = 2
sub = "about"

[[rows]]
key = "on"
kind = "switch"
section = "look"
order = 10
"#;

/// A page with a choice its owner refuses.
const STRAY: &str = r#"
[[rows]]
key = "look"
kind = "choice"
section = "look"
order = 10
choices = ["both", "words"]
"#;

/// A switch over two words, the second of which its owner refuses.
const LOOSE: &str = r#"
[[rows]]
key = "look"
kind = "switch"
section = "look"
order = 10
choices = ["icons", "bothh"]
"#;

#[test]
fn a_page_shows_its_keys_by_section_in_row_order_and_walks_to_its_ends() {
    let owner = OwnerPage::of(&spec(PAGE));
    owner.assert_keys(MAIN, ADVANCED, &["hidden"]);
    owner.assert_reach(&[reach_ends("speed", 1, 9)]);
    owner.assert_reach(&[reach_ends("speed", 2, 10).with("speed", 2)]);
}

#[test]
#[should_panic(expected = "speed")]
fn a_walk_that_stops_short_of_an_end_fails() {
    OwnerPage::of(&spec(PAGE)).assert_reach(&[reach("speed", &SPEED)]);
}

#[test]
#[should_panic(expected = "the number rows walked")]
fn a_number_row_left_unwalked_fails() {
    OwnerPage::of(&spec(PAGE)).assert_reach(&[]);
}

#[test]
#[should_panic(expected = "speed has no value")]
fn a_walk_from_values_without_its_key_names_the_key() {
    let owner = OwnerPage::of(&spec(PAGE));
    let _ = owner.end(owner.row("speed"), &Table::new(), true);
}

#[test]
#[should_panic(expected = "neither shown nor absent")]
fn a_setting_neither_shown_nor_absent_fails() {
    OwnerPage::of(&spec(PAGE)).assert_keys(MAIN, ADVANCED, &[]);
}

#[test]
#[should_panic(expected = "the main pages")]
fn keys_out_of_row_order_fail() {
    let main: &[Expected<'_>] = &[(Section::Sounds, &["speed"]), (Section::Look, &["on"])];
    OwnerPage::of(&spec(PAGE)).assert_keys(main, ADVANCED, &["hidden"]);
}

#[test]
#[should_panic(expected = "the main pages")]
fn a_row_in_another_section_fails() {
    let main: &[Expected<'_>] = &[(Section::Look, &["on", "speed"])];
    OwnerPage::of(&spec(PAGE)).assert_keys(main, ADVANCED, &["hidden"]);
}

#[test]
#[should_panic(expected = "look refuses its choice \"bothh\"")]
fn a_switchs_word_the_owner_refuses_fails() {
    let _ = OwnerPage::of(&spec(LOOSE));
}

#[test]
#[should_panic(expected = "refuses its choice")]
fn a_choice_the_owner_refuses_fails() {
    let _ = OwnerPage::of(&spec(STRAY));
}

#[test]
fn a_row_on_a_sub_page_is_shown_there_and_on_neither_main_page() {
    let page = OwnerPage::of(&spec(ABOUT));
    page.assert_keys(&[(Section::Look, &["on"])], &[], &["look", "hidden"]);
    assert_eq!(page.sub_keys(SubPage::About), ["speed"]);
    let none = OwnerPage::of(&spec(PAGE));
    assert_eq!(none.sub_keys(SubPage::About), [""; 0]);
}
