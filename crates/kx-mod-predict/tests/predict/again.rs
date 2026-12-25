//! A box told again under the same id and kind, as apps do at a click in their own page: it is no new box, so the lane,
//! its round, a menu and a chip on its way stay as they are.

use crate::rig::{Rig, plant};
use kx_mod_predict::Msg;
use kx_module_api::ports::{ChipKind, ChipPicked, FieldKind, WordsAsk};

/// A rig in English in a text box, with `hel` typed.
fn typing() -> Rig {
    let mut rig = Rig::build(|f, _| plant(f, "en", &["hello", "help"]));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("hel");
    rig
}

/// The box in front is told once more as it is.
fn again(rig: &mut Rig) {
    rig.fakes.field.turn(FieldKind::Text);
    rig.told();
}

#[test]
fn the_word_goes_on_and_a_tap_on_the_lane_drawn_before_still_types() {
    let mut rig = typing();
    let (round, reads) = (rig.lane().round, rig.fakes.field.before_calls());
    again(&mut rig);
    assert_eq!(rig.words(), ["hello", "help"]);
    assert_eq!(
        rig.lane().round,
        round,
        "nothing changed, so nothing is told"
    );
    assert_eq!(rig.fakes.field.before_calls(), reads, "nor read");
    rig.send(Msg::Picked(ChipPicked { round, index: 0 }));
    assert_eq!(rig.typed_words(), [(0, "lo ".to_owned())]);
}

#[test]
fn the_undo_chip_stays() {
    let mut rig = typing();
    rig.ask(WordsAsk::Forget);
    rig.pick(0);
    again(&mut rig);
    assert_eq!(rig.chips()[0].1, ChipKind::Undo);
}

#[test]
fn a_pick_on_its_way_still_holds_the_lane() {
    let mut rig = typing();
    rig.pick(0);
    let held = rig.lane();
    again(&mut rig);
    assert_eq!(rig.lane(), held, "the keyboard has not told its text yet");
}
