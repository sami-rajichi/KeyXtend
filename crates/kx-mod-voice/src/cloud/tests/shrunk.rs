//! Step lists the property once failed on, replayed through its own step and check.

use super::props::{Step, apply, check, named, seeded, tables, used, waiting};
use crate::services::Services;
use crate::services::tests::NOT_OFFERED;
use crate::settings::VoiceSettings;

/// Replays `steps` from the property's start through its step and check, as its run does; the settings after each.
fn replay(tables: &[Services], steps: &[Step]) -> Vec<VoiceSettings> {
    let (mut at, mut s) = (0, seeded(&tables[0]));
    let mut after = Vec::new();
    for step in steps {
        let before = [used, waiting, named].map(|f| f(&tables[at], &s));
        apply(step, tables, &mut at, &mut s);
        check(step, &tables[at], &s, &before).unwrap();
        after.push(s.clone());
    }
    after
}

/// Shrunk from seed `cc a781f34a`: Cloud On in the file brings back a pick of a row only a later table offers.
#[test]
fn cloud_on_in_the_file_brings_back_the_hidden_rows_pick() {
    use Step::{Confirm, Load, Pick, Raw};
    let tables = tables();
    let steps = [Load(5), Confirm(3), Pick(0, 3, 5), Raw(false), Raw(true)];
    let after = replay(&tables, &steps);
    // The picked language's service in the loaded table, so a refused step fails here.
    let picked = |s: &VoiceSettings| used(&tables[5], s)[0].clone();
    let hidden = Some(NOT_OFFERED[0].to_owned());
    assert!(after[1].services.contains_key(NOT_OFFERED[0]), "confirmed");
    assert_eq!(picked(&after[2]), hidden, "picked");
    assert_eq!(picked(&after[3]), None, "cloud off");
    assert_eq!(picked(&after[4]), hidden, "back with cloud on");
}
