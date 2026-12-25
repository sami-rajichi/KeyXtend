//! The one dated research cross-check: the shipped rows as their pages, all read again on 2026-12-24 before 1.0, give
//! them. Only these files pin dated facts, so a refresh edits them and the tables; every other test reads the table.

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

/// The first reading's day, which only Custom keeps, as it has no page to read again, and the day of all the others.
const FIRST: (u16, u8, u8) = (2026, 11, 17);
const LATEST: (u16, u8, u8) = (2026, 12, 24);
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
fn every_row_with_a_page_was_read_again_and_custom_keeps_the_first_reading() {
    for row in shipped().rows() {
        let paged = row.facts.source.is_some();
        let (y, m, d) = if paged { LATEST } else { FIRST };
        assert_eq!(row.facts.read, Date::new(y, m, d).unwrap(), "{}", row.id);
    }
}

#[test]
fn the_cards_prices_cover_15_and_60_hours_of_sound_a_month() {
    let hours = (shipped().light_hours(), shipped().heavy_hours());
    assert_eq!(hours, (15, 60), "light and heavy use");
}
