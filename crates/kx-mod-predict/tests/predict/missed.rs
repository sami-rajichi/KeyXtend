//! The system names no box for a moment, as on a busy PC: the word goes at once, and comes back from what the box holds
//! once the box is named again, by the watch itself or after the next letter or click.

use crate::rig::{Rig, plant};
use kx_mod_predict::Msg;
use kx_module_api::ports::FieldKind;

/// A rig in English in a text box that tells `hel`, typed there, then named by nobody.
fn missed() -> Rig {
    let mut rig = Rig::build(|f, _| plant(f, "en", &["hello", "help", "water"]));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("hel");
    assert_eq!(rig.words(), ["hello", "help"]);
    rig.fakes.field.set_before(Some("hel"));
    rig.fakes.field.miss();
    rig.told();
    assert_ne!(rig.words(), ["hello", "help"], "an unknown box has no word");
    rig
}

#[test]
fn the_word_typed_before_a_miss_is_offered_again_from_what_the_box_holds() {
    let mut rig = missed();
    rig.fakes.field.find();
    rig.told();
    assert_eq!(rig.words(), ["hello", "help"]);
    rig.pick(0);
    assert_eq!(rig.typed_words(), [(0, "lo ".to_owned())]);
}

#[test]
fn a_letter_after_a_miss_brings_the_box_and_its_word_back() {
    let mut rig = missed();
    rig.fakes.field.set_before(Some("hell"));
    rig.typed("l");
    assert_eq!(rig.words(), ["hello"]);
}

#[test]
fn a_click_after_a_miss_brings_the_box_and_its_word_back() {
    let mut rig = missed();
    rig.send(Msg::Pressed(false));
    assert_eq!(rig.words(), ["hello", "help"]);
}
