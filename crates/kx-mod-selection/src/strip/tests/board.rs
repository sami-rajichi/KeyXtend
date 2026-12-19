//! An app that hides where its text is on the screen (ADR-0099, ADR-0106): the strip of its selection, and Paste at its
//! caret, sit by the keyboard, while one with no box and no such word shows none.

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

/// A bare caret `offset` characters into box 1 of an app that hides its place.
fn hidden_caret(offset: i32) -> SelSpot {
    SelSpot {
        selected: false,
        unplaced: false,
        offset: Some(offset),
        ..unplaced(1, SelKind::Editable)
    }
}

#[test]
fn a_click_at_a_caret_whose_app_hides_its_place_shows_paste_by_the_keyboard() {
    let mut rig = Rig::new();
    let (_, chips, spot) = shown(rig.step(click(hidden_caret(3))));
    assert!(spot.board && chips == [Paste], "{spot:?} {chips:?}");
    assert_eq!(rig.step(look(hidden_caret(3))), None, "the same caret");
    let moved = rig.step(look(hidden_caret(4)));
    assert_eq!(moved, Some(ChipsView::Hidden), "the caret moved");
}

#[test]
fn a_hidden_caret_shows_paste_only_after_a_click_and_when_the_app_tells_it() {
    let mut rig = Rig::new();
    assert_eq!(rig.step(look(hidden_caret(3))), None, "no click");
    let untold = SelSpot {
        offset: None,
        ..hidden_caret(3)
    };
    assert_eq!(rig.step(click(untold)), None, "no caret told");
}

#[test]
fn a_placed_selection_keeps_its_lines() {
    let mut rig = Rig::new();
    let (_, _, spot) = shown(rig.step(look(sel(1, SelKind::Editable, 40))));
    assert!(!spot.board && spot == on_line(40));
}
