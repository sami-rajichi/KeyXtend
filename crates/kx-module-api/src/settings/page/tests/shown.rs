//! A setting's number as its unit shows it: its digits, its unit's name and the number its plural form follows.

use super::super::{Digits, Unit, milli};
use toml::Value;

/// `value` in `unit`: its unit's name, its digits with English marks and the number its plural form follows.
fn read(value: impl Into<Value>, unit: Unit) -> (Option<&'static str>, String, Option<u128>) {
    let shown = unit.shown(milli(&value.into()).unwrap());
    (shown.unit, shown.digits.text(".", ","), shown.plural)
}

#[test]
fn a_number_reads_in_its_unit() {
    let whole = [
        (2000, Unit::MsAsSeconds, "seconds", "2", 2),
        (90, Unit::SecondsOrMinutes, "seconds", "90", 90),
        (120, Unit::SecondsOrMinutes, "minutes", "2", 2),
        (512, Unit::Mb, "mb", "512", 512),
        (2048, Unit::Mb, "gb", "2", 2),
        (14, Unit::Days, "days", "14", 14),
        (5000, Unit::Texts, "texts", "5,000", 5000),
    ];
    for (value, unit, name, digits, plural) in whole {
        assert_eq!(
            read(value, unit),
            (Some(name), digits.to_owned(), Some(plural)),
            "{unit:?}"
        );
    }
    let factor = (Some("percent"), "125".to_owned(), Some(125));
    assert_eq!(read(1.25, Unit::FactorAsPercent), factor);
    let bare = (None, "1,234,567".to_owned(), Some(1_234_567));
    assert_eq!(read(1_234_567, Unit::Count), bare);
}

#[test]
fn a_fraction_follows_no_number_even_when_its_digits_round_to_one() {
    let cases = [
        (Value::from(1500), Unit::MsAsSeconds, "seconds", "1.5"),
        (Value::from(0.1), Unit::Seconds, "seconds", "0.1"),
        (Value::from(1536), Unit::Mb, "gb", "1.5"),
        (Value::from(1100), Unit::Mb, "gb", "1.07"),
        (Value::from(1025), Unit::Mb, "gb", "1"),
    ];
    for (value, unit, name, digits) in cases {
        assert_eq!(read(value, unit), (Some(name), digits.to_owned(), None));
    }
}

#[test]
fn every_unit_but_a_bare_count_has_a_name() {
    for unit in Unit::ALL {
        assert_eq!(
            unit.shown(1000).unit.is_none(),
            unit == Unit::Count,
            "{unit:?}"
        );
    }
}

#[test]
fn what_is_no_number_from_0_has_no_thousandths() {
    for value in [
        Value::from(-1),
        Value::from(-0.1),
        Value::from(f64::NAN),
        Value::from("5"),
        Value::from(true),
    ] {
        assert_eq!(milli(&value), None, "{value}");
    }
    assert_eq!(milli(&Value::from(0)), Some(0));
    assert_eq!(milli(&Value::from(f64::INFINITY)), Some(u128::MAX));
}

#[test]
fn digits_round_half_up_and_keep_their_zeros_unless_trimmed() {
    let text = |num, den, places, trim| Digits::of(num, den, places, trim).text(",", ".");
    assert_eq!(text(4000, 1000, 1, false), "4,0");
    assert_eq!(text(4000, 1000, 1, true), "4");
    assert_eq!(text(1005, 100, 1, true), "10,1");
    assert_eq!(text(15, 10, 0, false), "2");
    assert_eq!(text(1, 0, 2, true), "0");
    assert_eq!(Digits::whole(1_000).text(",", "."), "1.000");
}
