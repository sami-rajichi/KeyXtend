//! The moves: steps that skip what the check refuses, a step and a step key, choices, flips, ticks, ends and Custom.

use super::*;

/// The most `chips` the check takes.
const MOST: i64 = 7;
/// A step list where 30 is one the check refuses.
const STEPS: &str = "key = \"limit_s\"\nkind = \"number\"\nsection = \"scroll\"\norder = 1\nunit = \"seconds_or_minutes\"\nsteps = [0, 10, 30, 60, 120]";

/// Takes every value.
fn any(_: &Value) -> bool {
    true
}

/// Takes every whole number but 30.
fn not_30(v: &Value) -> bool {
    v.as_integer().is_some_and(|n| n != 30)
}

/// A number row keyed `key` with `walk`.
fn number(key: &str, walk: &str) -> Row {
    row(&format!(
        "key = \"{key}\"\nkind = \"number\"\nsection = \"predict\"\norder = 1\nunit = \"count\"\n{walk}"
    ))
}

#[test]
fn steps_walk_to_the_next_step_the_check_takes_and_skip_a_refused_one() {
    let row = row(STEPS);
    let at = |v: i64| table(&format!("limit_s = {v}"));
    assert_eq!(row.moved(&at(10), true, not_30), Some(Value::Integer(60)));
    assert_eq!(row.moved(&at(60), false, not_30), Some(Value::Integer(10)));
    assert_eq!(row.moved(&at(10), true, any), Some(Value::Integer(30)));
    assert_eq!(
        row.moved(&at(45), true, any),
        Some(Value::Integer(60)),
        "a value between steps"
    );
    assert_eq!(row.moved(&at(45), false, not_30), Some(Value::Integer(10)));
    assert_eq!(row.moved(&at(120), true, any), None);
    assert_eq!(row.moved(&at(0), false, any), None);
    assert_eq!(
        row.moved(&at(10), true, |v| v.as_integer() == Some(10)),
        None,
        "every step beyond refused"
    );
}

#[test]
fn ends_are_where_nothing_beyond_is_taken() {
    let row = row(STEPS);
    let at = |v: i64| table(&format!("limit_s = {v}"));
    assert_eq!(
        row.ends(&at(0), any),
        Ends {
            low: true,
            high: false
        }
    );
    assert_eq!(
        row.ends(&at(120), any),
        Ends {
            low: false,
            high: true
        }
    );
    assert_eq!(
        row.ends(&at(10), |v| v.as_integer().is_some_and(|n| n <= 10)),
        Ends {
            low: false,
            high: true
        }
    );
    assert_eq!(row.ends(&at(10), any), Ends::default());
}

#[test]
fn a_step_adds_or_takes_once_and_a_refusal_is_an_end() {
    let row = number("chips", "step = 1");
    let upto = |v: &Value| v.as_integer().is_some_and(|n| n <= MOST);
    assert_eq!(
        row.moved(&table("chips = 5"), true, upto),
        Some(Value::Integer(6))
    );
    assert_eq!(
        row.moved(&table("chips = 5"), false, upto),
        Some(Value::Integer(4))
    );
    assert_eq!(
        row.moved(&table(&format!("chips = {MOST}")), true, upto),
        None
    );
    assert!(row.ends(&table(&format!("chips = {MOST}")), upto).high);
    let top = table(&format!("chips = {}", i64::MAX));
    assert_eq!(row.moved(&top, true, any), None, "no overflow");
}

#[test]
fn a_float_step_lands_on_its_own_decimals() {
    let row = number("hold", "step = 0.1");
    assert_eq!(
        row.moved(&table("hold = 1.5"), true, any),
        Some(Value::Float(1.6))
    );
    assert_eq!(
        row.moved(&table("hold = 0.3"), false, any),
        Some(Value::Float(0.2))
    );
    let whole = number("hold", "step = 1");
    assert_eq!(
        whole.moved(&table("hold = 1.5"), true, any),
        Some(Value::Float(2.5))
    );
}

#[test]
fn a_step_key_steps_by_that_settings_value() {
    let row = number("size", "step_key = \"size_step\"");
    let mut values = table("size = 1.0\nsize_step = 0.05");
    for want in [1.05, 1.1, 1.15] {
        let next = row.moved(&values, true, any).unwrap();
        assert_eq!(next, Value::Float(want));
        values.insert("size".into(), next);
    }
    assert_eq!(
        row.moved(&table("size = 1.0"), true, any),
        None,
        "no step value"
    );
}

/// The Look section's mode row.
fn mode() -> Row {
    row(
        "key = \"mode\"\nkind = \"choice\"\nsection = \"look\"\norder = 1\nchoices = [\"light\", \"dark\", \"auto\"]",
    )
}

#[test]
fn a_choice_moves_to_the_next_one_taken_and_custom_sits_before_the_first() {
    let row = mode();
    let at = |name: &str| table(&format!("mode = \"{name}\""));
    let name = |n: &str| Some(Value::from(n));
    assert_eq!(row.moved(&at("light"), true, any), name("dark"));
    assert_eq!(row.moved(&at("auto"), false, any), name("dark"));
    assert_eq!(
        row.moved(&at("light"), true, |v| v.as_str() != Some("dark")),
        name("auto")
    );
    assert_eq!(row.moved(&at("auto"), true, any), None);
    assert_eq!(
        row.ends(&at("light"), any),
        Ends {
            low: true,
            high: false
        }
    );
    assert_eq!(row.moved(&at("sepia"), true, any), name("light"), "Custom");
    assert_eq!(row.moved(&at("sepia"), false, any), None);
}

#[test]
fn a_switch_flips_its_flag_unless_refused() {
    let on = row("key = \"on\"\nkind = \"switch\"\nsection = \"predict\"\norder = 1");
    assert_eq!(
        on.flipped(&table("on = true"), any),
        Some(Value::Boolean(false))
    );
    assert_eq!(
        on.flipped(&table("on = false"), any),
        Some(Value::Boolean(true))
    );
    assert_eq!(on.flipped(&table("on = true"), |_| false), None);
    assert_eq!(on.flipped(&table("on = \"yes\""), any), None);
    assert_eq!(
        on.moved(&table("on = true"), true, any),
        None,
        "a switch does not step"
    );
    assert_eq!(
        mode().flipped(&table("mode = true"), any),
        None,
        "only a switch flips"
    );
}

#[test]
fn a_switch_over_two_words_is_on_only_at_its_on_word_and_a_flip_writes_the_other() {
    let look = row(
        "key = \"look\"\nkind = \"switch\"\nsection = \"system\"\norder = 1\nchoices = [\"off\", \"on\"]",
    );
    for (now, on, next) in [
        ("ask", false, "on"),
        ("off", false, "on"),
        ("on", true, "off"),
    ] {
        let values = table(&format!("look = \"{now}\""));
        assert_eq!(look.is_on(&values), on, "{now}");
        assert_eq!(look.flipped(&values, any), Some(Value::from(next)), "{now}");
        assert_eq!(look.flipped(&values, |_| false), None, "{now} refused");
    }
    assert_eq!(look.flipped(&table("look = true"), any), None, "no word");
    assert!(!look.is_on(&table("look = true")));
}

#[test]
fn a_plain_switch_is_on_at_true_and_no_other_kind_is() {
    let on = row("key = \"on\"\nkind = \"switch\"\nsection = \"predict\"\norder = 1");
    assert!(on.is_on(&table("on = true")));
    assert!(!on.is_on(&table("on = false")) && !on.is_on(&table("")));
    assert!(!mode().is_on(&table("mode = true")));
}

/// Quick-fill's check days.
fn days() -> Row {
    row(
        "key = \"check_days\"\nkind = \"chips\"\nsection = \"quickfill\"\norder = 1\nunit = \"days\"\nchoices = [1, 3, 7, 14, 30]",
    )
}

#[test]
fn a_tick_puts_a_chip_in_or_out_in_the_order_of_the_choices() {
    let row = days();
    let at = |list: &str| table(&format!("check_days = {list}"));
    let list = |text: &str| Some(table(&format!("v = {text}"))["v"].clone());
    let int = Value::Integer;
    assert_eq!(row.ticked(&at("[1, 30]"), &int(7), any), list("[1, 7, 30]"));
    assert_eq!(row.ticked(&at("[1, 7, 30]"), &int(30), any), list("[1, 7]"));
    assert_eq!(row.ticked(&at("[30, 1]"), &int(3), any), list("[1, 3, 30]"));
    assert_eq!(
        row.ticked(&at("[5, 30]"), &int(1), any),
        list("[1, 30]"),
        "a tick rewrites the list from the chips, so a Custom day goes"
    );
    let names = super::row(
        "key = \"look\"\nkind = \"chips\"\nsection = \"selection\"\norder = 1\nchoices = [\"word\", \"line\", \"all\"]",
    );
    let looks = table("look = [\"all\"]");
    assert_eq!(
        names.ticked(&looks, &Value::from("word"), any),
        list("[\"word\", \"all\"]")
    );
    assert_eq!(row.ticked(&at("[1]"), &int(2), any), None, "not a chip");
    assert_eq!(row.ticked(&at("7"), &int(1), any), None, "not a list");
    assert_eq!(row.ticked(&at("[1]"), &int(1), |_| false), None);
    assert_eq!(
        mode().ticked(&table("mode = []"), &int(1), any),
        None,
        "only chips tick"
    );
}

#[test]
fn custom_is_a_value_no_choice_or_chip_matches() {
    let (mode, days) = (mode(), days());
    assert!(!mode.is_custom(&Value::from("dark")));
    assert!(mode.is_custom(&Value::from("sepia")));
    assert!(!days.is_custom(&table("v = [1, 30]")["v"]));
    assert!(!days.is_custom(&table("v = []")["v"]));
    assert!(days.is_custom(&table("v = [1, 5]")["v"]));
    assert!(days.is_custom(&Value::Integer(1)), "not a list");
    assert!(
        !number("chips", "step = 1").is_custom(&Value::Integer(99)),
        "a number is never Custom"
    );
}

#[test]
fn a_key_the_values_lack_moves_nowhere() {
    let empty = Table::new();
    assert_eq!(row(STEPS).moved(&empty, true, any), None);
    assert_eq!(mode().moved(&empty, true, any), None);
    assert_eq!(days().ticked(&empty, &Value::Integer(1), any), None);
}
