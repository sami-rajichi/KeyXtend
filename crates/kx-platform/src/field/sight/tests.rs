//! When the next look is due after a miss: by itself after each wait of the table, then only after a letter or a click.

use super::*;

/// The waits of these tests.
const GAPS: [Duration; 2] = [Duration::from_millis(10), Duration::from_millis(40)];

/// `ms` milliseconds after the start.
fn at(ms: u64) -> Mono {
    Mono::default().saturating_add(Duration::from_millis(ms))
}

#[test]
fn the_shipped_waits_parse_and_grow() {
    assert!(!gaps().is_empty(), "a miss is made good by itself");
    assert!(gaps().is_sorted_by(|a, b| a < b), "{:?}", gaps());
}

#[test]
fn a_named_box_is_never_due_and_a_letter_changes_nothing() {
    let mut sight = Sight::Named;
    assert_eq!((sight.wait(at(0)), sight.due(at(9_999))), (None, None));
    assert!(!sight.nudge(&GAPS, at(1)));
    assert_eq!(sight, Sight::Named);
}

#[test]
fn each_miss_waits_its_own_time_and_after_the_last_none_is_due() {
    let first = Sight::Named.missed(0, &GAPS, at(100));
    assert_eq!(first.wait(at(100)), Some(GAPS[0]));
    assert_eq!((first.due(at(109)), first.due(at(110))), (None, Some(1)));
    assert_eq!(first.wait(at(500)), Some(Duration::ZERO), "overdue is now");
    let second = first.missed(1, &GAPS, at(110));
    assert_eq!((second.due(at(149)), second.due(at(150))), (None, Some(2)));
    let last = second.missed(2, &GAPS, at(150));
    assert_eq!((last.wait(at(150)), last.due(at(9_999))), (None, None));
}

#[test]
fn an_events_miss_keeps_the_coming_looks_time_and_counts_anew_for_its_box() {
    let second = Sight::Named.missed(1, &GAPS, at(0));
    for ms in [5, 39, 40, 60] {
        let theirs = second.missed(0, &GAPS, at(ms));
        assert_eq!(
            (theirs.due(at(39)), theirs.due(at(40))),
            (None, Some(1)),
            "at {ms} ms"
        );
    }
    let spent = second.missed(2, &GAPS, at(40));
    let anew = spent.missed(0, &GAPS, at(70));
    assert_eq!((anew.due(at(79)), anew.due(at(80))), (None, Some(1)));
}

#[test]
fn a_letter_makes_one_look_due_after_the_first_wait_once_none_is_coming() {
    let mut coming = Sight::Named.missed(0, &GAPS, at(0));
    assert!(!coming.nudge(&GAPS, at(1)), "one comes by itself");
    assert_eq!(coming.wait(at(1)), Some(Duration::from_millis(9)));
    let mut spent = Sight::Named.missed(2, &GAPS, at(0));
    assert!(spent.nudge(&GAPS, at(5)));
    assert_eq!((spent.due(at(14)), spent.due(at(15))), (None, Some(3)));
    assert!(
        !spent.nudge(&GAPS, at(6)),
        "one look for the letters before it"
    );
    let after = spent.missed(3, &GAPS, at(17));
    assert_eq!(
        after.wait(at(17)),
        None,
        "a miss again waits for the next one"
    );
}
