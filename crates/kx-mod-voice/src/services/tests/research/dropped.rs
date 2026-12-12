//! The services the owner dropped on 2026-12-10 (P13.5 design §4): Lemonfox and the four hidden ones are in no table,
//! the language sets only they named are gone, MAI-Transcribe 2.5 takes MAI-Transcribe 2's place, and no row offers
//! more models than the table allows.

use super::*;

/// The language sets only they named: Lemonfox's English names and `DeepInfra`'s English only.
const SETS: [&str; 2] = ["whisper-names", "english"];
/// The model 2.5 replaced on `OpenRouter`.
const OLD_MAI: &str = "microsoft/mai-transcribe-2";

#[test]
fn the_dropped_services_and_the_sets_only_they_named_are_in_no_table() {
    for id in DROPPED {
        assert!(shipped().get(id).is_none(), "{id}");
    }
    let sets: BTreeMap<String, LangCodes> = toml::from_str(LANGS).unwrap();
    for set in SETS {
        assert!(!sets.contains_key(set), "{set}");
    }
    let mut ids = shipped().rows().iter().flat_map(|r| &r.models);
    assert!(ids.all(|m| m.id != OLD_MAI), "2.5 replaces it");
}

#[test]
fn no_row_offers_more_models_than_the_table_allows() {
    let most: usize = field_of(head_line("max_models"), "max_models")
        .parse()
        .unwrap();
    for row in shipped().rows() {
        assert!(row.models.len() <= most, "{}", row.id);
    }
}
