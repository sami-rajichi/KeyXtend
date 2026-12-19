//! An owner's offered lists: none without a reader, each source's in its owner's order, asked once.

use super::*;
use crate::SettingsError;
use std::cell::Cell;

thread_local! {
    /// How many times `asked` ran on this thread, so tests running side by side never count each other's asks.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// A value and its name.
fn offer(value: &str, name: &str) -> Offer {
    Offer {
        value: value.to_owned(),
        name: name.to_owned(),
    }
}

/// An owner's lists: one site and two languages, no themes.
fn asked(source: ChoiceSource) -> Vec<Offer> {
    ASKED.set(ASKED.get() + 1);
    match source {
        ChoiceSource::Sites => vec![offer("google", "Google Translate")],
        ChoiceSource::Langs => vec![offer("fr", "Français"), offer("ar", "العربية")],
        ChoiceSource::Themes => Vec::new(),
    }
}

/// A spec offering `offers`.
fn spec(offers: Option<Offers>) -> SettingsSpec {
    let validate: fn(&toml::Table) -> Result<(), SettingsError> = |_| Ok(());
    SettingsSpec {
        version: 1,
        defaults: "",
        migrations: &[],
        validate,
        page: "",
        live: false,
        offers,
    }
}

#[test]
fn an_owner_without_offers_lists_nothing_for_any_source() {
    let none = Offered::of(&spec(None));
    assert_eq!(none, Offered::default());
    assert!(ChoiceSource::ALL.iter().all(|&s| none.get(s).is_empty()));
}

#[test]
fn each_source_lists_its_owners_offers_in_order_each_asked_once() {
    let before = ASKED.get();
    let offered = Offered::of(&spec(Some(asked)));
    assert_eq!(ASKED.get() - before, ChoiceSource::ALL.len());
    assert_eq!(
        offered.get(ChoiceSource::Sites),
        [offer("google", "Google Translate")]
    );
    let langs: Vec<&str> = offered
        .get(ChoiceSource::Langs)
        .iter()
        .map(|o| o.value.as_str())
        .collect();
    assert_eq!(langs, ["fr", "ar"]);
    assert!(offered.get(ChoiceSource::Themes).is_empty());
}

#[test]
fn lists_gathered_by_hand_read_as_an_owners_and_an_empty_one_is_dropped() {
    let lists = ChoiceSource::ALL.map(|s| (s, asked(s)));
    let gathered: Offered = lists.into_iter().collect();
    assert_eq!(gathered, Offered::of(&spec(Some(asked))));
}
