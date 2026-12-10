//! The room over the bus: the module asks the ui for it as it starts, and a `ChipRoom` from the ui shows
//! one more chip per hidden part at once.

use super::{Live, WAIT, hear, lane_of, lang};
use crate::rig::{DAY, blob, learner};
use kx_module_api::Redacted;
use kx_module_api::ports::{ChipRoom, ChipRoomAsk, FieldKind, Piece, Suggested, Typed};
use kx_platform_fake::{FakeFieldWatch, FakeSealedStore, FakeWordPacks};
use std::sync::Arc;

#[test]
fn a_module_that_starts_asks_for_the_room_and_a_room_from_the_ui_widens_the_lane() {
    let (field, store) = (FakeFieldWatch::new(), FakeSealedStore::new());
    let known = learner("en", &["sad", "safe", "sage", "sail", "salt", "same"], DAY);
    store.plant(&blob("en"), known.to_bytes());
    field.focus(FieldKind::Text);
    field.set_ends(Some(true));
    let listen = |bus: &kx_module_api::Bus| (hear::<ChipRoomAsk>(bus), hear::<Suggested>(bus));
    let (mut run, ((_a, asks), (_l, lanes))) =
        Live::start(&field, Arc::new(FakeWordPacks::new()), &store, listen);
    assert_eq!(asks.recv_timeout(WAIT), Ok(ChipRoomAsk), "asked at start");
    run.send(&lang("en"));
    run.send(&Typed {
        piece: Piece::Text(Redacted::new("sa".to_owned())),
    });
    lane_of(&lanes, &["sad", "safe", "sage", "sail", "salt"]);
    run.send(&ChipRoom { extra: 1 });
    lane_of(&lanes, &["sad", "safe", "sage", "sail", "salt", "same"]);
    run.stop();
}
