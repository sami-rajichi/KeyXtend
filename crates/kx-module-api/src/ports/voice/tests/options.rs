//! The Options page's rows: a factor, the auto count, each number's unit and each ends, which are Settings' own.

use super::panel::{holds, shown};
use crate::ports::Hundredths;
use crate::ports::voice::*;

/// A live row for `key`.
const fn option(key: &'static str, value: OptionValue) -> OptionRow {
    OptionRow {
        key,
        value,
        live: true,
    }
}

/// A number in `unit`, at its lowest when `low`.
const fn number(value: u32, auto: Option<u32>, unit: OptionUnit, low: bool) -> OptionValue {
    OptionValue::Number {
        value,
        auto,
        unit,
        ends: Ends { low, high: false },
    }
}

#[test]
fn options_carry_a_factor_the_auto_count_and_each_ends() {
    let factor = OptionValue::Factor {
        value: Hundredths(150),
        ends: Ends::default(),
    };
    let place = OptionValue::Choice {
        name: "top",
        ends: Ends {
            low: false,
            high: true,
        },
    };
    let rows = vec![
        option("card_gain", factor),
        option("threads", number(0, Some(8), OptionUnit::Count, true)),
        option(
            "done_ms",
            number(9_000, None, OptionUnit::MsAsSeconds, false),
        ),
        option("place", place),
    ];
    let shown = shown(VoiceSheet::Options(rows));
    let parts = [
        "Hundredths(150)",
        "auto: Some(8)",
        "unit: Count",
        "unit: MsAsSeconds",
        "low: true",
        "high: true",
        "\"top\"",
    ];
    holds(&shown, &parts);
}

// Insert the text (owner, 2026-11-17): two chips, and the hint on the row below while the second is chosen.
#[test]
fn a_pair_names_both_its_choices_and_its_hint_takes_a_row_of_its_own() {
    let pair = OptionValue::Pair {
        names: ["type", "paste"],
        second: true,
    };
    let rows = vec![option("insert", pair), option("insert", OptionValue::Hint)];
    let shown = shown(VoiceSheet::Options(rows));
    holds(&shown, &["\"type\"", "\"paste\"", "second: true", "Hint"]);
}

#[test]
fn the_options_unit_and_ends_are_settings_own() {
    assert_eq!(OptionUnit::ALL, crate::page::Unit::ALL);
    let ends: crate::page::Ends = Ends::default();
    assert_eq!(
        ends,
        Ends {
            low: false,
            high: false
        }
    );
}
