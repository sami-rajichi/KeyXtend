//! The one dated research cross-check: the shipped rows as their pages read 2026-11-17 give them (those read again,
//! 2026-11-21, and Gemini and `OpenRouter` on 2026-12-10). Only these files pin dated facts, so a check-day refresh
//! edits them and the tables; every other test reads the table.

use super::*;
use kx_module_api::ports::Fact;

mod assembly;
mod codes;
mod dropped;
mod eleven;
mod gemini;
mod groq;
mod router;
mod rows;

/// `fact`'s text id and its values by name.
fn values(fact: &Fact) -> (&str, Vec<(&str, &FactValue)>) {
    let args = fact.args.iter().map(|a| (a.name.as_str(), &a.value));
    (fact.id.as_str(), args.collect())
}

/// `cents` in dollars, as a fact holds money.
fn usd(cents: u32) -> FactValue {
    FactValue::Money {
        amount: Hundredths(cents),
        currency: "USD".into(),
    }
}

/// The first reading's day, check day's for the rows read again then, and P13.5's for the rows read since.
const FIRST: (u16, u8, u8) = (2026, 11, 17);
const AGAIN: (u16, u8, u8) = (2026, 11, 21);
const LATEST: (u16, u8, u8) = (2026, 12, 10);
/// The rows whose pages were read again on check day.
const REREAD: [&str; 3] = ["groq", "elevenlabs", "assemblyai"];
/// The rows read again for P13.5.
const RELATEST: [&str; 2] = ["gemini", "openrouter"];
/// The rows the owner's real keys passed by hand: four on 2026-11-21, Custom on 2026-11-22, `OpenRouter` on 2026-11-23.
const TESTED: [&str; 6] = [
    "groq",
    "custom",
    "openrouter",
    "elevenlabs",
    "gemini",
    "assemblyai",
];

#[test]
fn only_the_rows_the_owners_real_keys_passed_are_marked_tested() {
    for row in shipped().rows() {
        let tested = TESTED.contains(&row.id.as_str());
        assert_eq!(row.untested, !tested, "{}", row.id);
    }
}

#[test]
fn the_rows_read_again_say_so_and_the_rest_keep_the_first_reading() {
    for row in shipped().rows() {
        let id = row.id.as_str();
        let (y, m, d) = match (REREAD.contains(&id), RELATEST.contains(&id)) {
            (_, true) => LATEST,
            (true, _) => AGAIN,
            _ => FIRST,
        };
        assert_eq!(row.facts.read, Date::new(y, m, d).unwrap(), "{id}");
    }
}

#[test]
fn the_cards_prices_cover_15_and_60_hours_of_sound_a_month() {
    let hours = (shipped().light_hours(), shipped().heavy_hours());
    assert_eq!(hours, (15, 60), "light and heavy use");
}
