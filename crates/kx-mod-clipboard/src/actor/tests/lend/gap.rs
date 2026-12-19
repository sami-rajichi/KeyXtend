//! The gap before the clipboard goes back counts from the keyboard's answer, even when the asker acts on its own answer
//! at once, as the voice module's thread may while the clipboard's still handles the paste.

use kx_module_api::ports::{ClipPart, TextPasted};
use std::time::Duration;

use super::super::rig::Rig;
use super::{SAID, lend};
use crate::fixture::text;

#[test]
fn the_gap_counts_from_the_answer_though_the_asker_moves_the_clock_on_hearing_it() {
    let mut rig = Rig::new();
    rig.fakes.clip.set_text(Some("kept"));
    let (clock, gap) = (rig.fakes.clock.clone(), rig.settings.paste_gap());
    let _asker = rig
        .actor
        .ports
        .bus
        .subscribe(move |_: &TextPasted| clock.advance(gap))
        .unwrap();
    lend(&mut rig);
    rig.answer(true);
    rig.advance(Duration::ZERO);
    let writes = rig.fakes.writer.writes();
    let said =
        |parts: &[ClipPart]| matches!(parts, [ClipPart::Text(t)] if t.expose().starts_with(SAID));
    assert_eq!(writes.len(), 2, "the text, then the clipboard back");
    assert!(said(&writes[0]), "the text, as ours");
    assert_eq!(writes[1], [text("kept")]);
}
