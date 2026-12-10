//! The room the top bar's hidden parts free: the actor asks for it as it begins, each freed chip shows one
//! more word up to the top of `[predict] chips`' range, and a change tells the lane again.

use crate::rig::{Heard, Rig, plant};
use kx_mod_predict::{CHIPS, Msg};
use kx_module_api::ports::FieldKind;

/// Words enough to fill any lane, all starting with `sa`.
const WORDS: [&str; 9] = [
    "sad", "safe", "sage", "sail", "salt", "same", "sand", "sane", "sash",
];

/// A rig in English that knows `WORDS`, in a text box where `sa` was typed.
fn typing() -> Rig {
    let mut rig = Rig::build(|f, _| plant(f, "en", &WORDS));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("sa");
    rig
}

#[test]
fn the_actor_asks_for_the_room_as_it_begins() {
    let rig = Rig::new();
    assert!(rig.all().contains(&Heard::RoomAsk), "{:?}", rig.all());
}

#[test]
fn each_freed_chip_shows_one_more_word_up_to_the_top_of_the_range() {
    let mut rig = typing();
    let chips = usize::from(rig.settings.chips);
    assert_eq!(rig.words().len(), chips);
    rig.send(Msg::Room(1));
    assert_eq!(rig.words().len(), chips + 1, "a new lane at once");
    rig.send(Msg::Room(9));
    let top = usize::from(*CHIPS.end());
    assert_eq!(rig.words().len(), top, "never past the top");
    rig.send(Msg::Room(0));
    assert_eq!(rig.words().len(), chips);
}

#[test]
fn the_same_room_told_again_brings_no_new_lane() {
    let mut rig = typing();
    rig.send(Msg::Room(1));
    let round = rig.lane().round;
    rig.send(Msg::Room(1));
    assert_eq!(rig.lane().round, round);
}
