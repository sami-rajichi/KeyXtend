//! A selection whose app hides where it is on the screen (ADR-0099): its strip sits by the keyboard, while one with no
//! box and no such word, or a bare caret there, shows none.

use super::*;

/// Box `id`'s selection in an app that hides its place, as Wayland apps do.
fn unplaced(id: u64, kind: SelKind) -> SelSpot {
    SelSpot {
        first: None,
        last: None,
        screen: Screen::default(),
        unplaced: true,
        ..sel(id, kind, 0)
    }
}

#[test]
fn an_unplaced_selection_shows_its_keycaps_by_the_keyboard() {
    let mut rig = Rig::new();
    let (_, chips, spot) = shown(rig.step(look(unplaced(1, SelKind::Editable))));
    assert_eq!(chips, [Copy, Cut, Paste, Translate]);
    assert!(spot.board, "{spot:?}");
    let (_, chips, spot) = shown(rig.step(look(unplaced(2, SelKind::ReadOnly))));
    assert!(spot.board && chips == [Copy, Translate]);
}

#[test]
fn a_selection_with_no_box_and_no_such_word_shows_nothing() {
    let mut rig = Rig::new();
    let spot = SelSpot {
        unplaced: false,
        ..unplaced(1, SelKind::Editable)
    };
    assert_eq!(rig.step(look(spot)), None);
}

#[test]
fn a_bare_caret_whose_app_hides_its_place_shows_no_paste() {
    let mut rig = Rig::new();
    let spot = SelSpot {
        selected: false,
        ..unplaced(1, SelKind::Editable)
    };
    assert_eq!(rig.step(click(spot)), None);
}

#[test]
fn a_placed_selection_keeps_its_lines() {
    let mut rig = Rig::new();
    let (_, _, spot) = shown(rig.step(look(sel(1, SelKind::Editable, 40))));
    assert!(!spot.board && spot == on_line(40));
}
