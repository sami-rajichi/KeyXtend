//! The actor over the fakes: the key and the light (`key`), the views and their times (`view`), the faults (`faults`),
//! the text and Copy (`typing`), Paste at once (`paste`), the store (`store`), the panel (`panel`), the cards' checks
//! (`cards`, `auto`), Compare (`compare`), cloud dictation (`cloud`) and the logs (`logs`); `rig` drives it without a
//! thread, hearing it through `taps`. Here: the start, its sweep of left files' part files, and the stop.

#![allow(
    clippy::unwrap_used,
    reason = "these tests and their rig fail the test on a failed setup"
)]

mod auto;
mod cards;
mod cloud;
mod compare;
mod fakes;
mod faults;
mod key;
mod lacks;
mod logs;
mod mark;
mod missed;
mod panel;
mod paste;
mod restart;
mod rig;
mod store;
mod taps;
mod typing;
mod view;

use std::path::Path;

use kx_module_api::Event;
use kx_module_api::ports::{Fingerprint, LayoutAsk, PART_EXT, VoiceBar, VoiceLit};
use kx_platform_fake::FileCall;

use super::Msg;
use crate::models::table;
use fakes::dir;
use rig::Rig;
use taps::Heard;

#[test]
fn the_start_tells_a_hidden_bar_and_no_light_then_asks_for_the_layout() {
    let mut rig = Rig::unbegun(|_, _| {});
    rig.actor.begin();
    rig.pump();
    let heard = rig.heard();
    assert!(
        matches!(&heard[0], Heard::View(page) if page.bar == VoiceBar::Hidden && page.panel.is_none())
    );
    assert_eq!(heard[1], Heard::Lit(VoiceLit::Off));
    assert_eq!(heard.last(), Some(&Heard::Ask(LayoutAsk::NAME)));
}

#[test]
fn the_start_reads_the_models_folder_and_watches_the_box_and_the_session() {
    let rig = Rig::new();
    assert_eq!(rig.fake.files.calls(FileCall::Scan), 1);
    assert_eq!(rig.fake.files.calls(FileCall::Fingerprint), 1);
    assert!(rig.fake.field.watching() && rig.fake.session.watching());
}

#[test]
fn the_start_deletes_a_left_files_part_and_keeps_the_rest() {
    let part = |file: &str| format!("{file}{PART_EXT}");
    let at = |name: String| Path::new(&dir()).join(name);
    let table = table().unwrap();
    let (left, known) = (&table.left()[0], &table.get("parakeet-v3-q8").unwrap().file);
    let gone = at(part(left));
    let above = Path::new(&dir()).parent().unwrap().join(part(left));
    let kept = [
        at(part(known)),
        at(left.clone()),
        at(part("any-gone-model.gguf")),
        at(part("my-model.bin")),
        above,
    ];
    let rig = Rig::build(|fake, _| {
        let print = Fingerprint::new([7; Fingerprint::BYTES]);
        kept.iter()
            .chain([&gone])
            .for_each(|f| fake.files.add_file(f, 1, print));
    });
    assert!(!rig.fake.files.has_file(&gone), "it can never finish");
    assert!(kept.iter().all(|f| rig.fake.files.has_file(f)));
    assert_eq!(rig.fake.files.calls(FileCall::Remove), 1);
}

#[test]
fn the_stop_closes_the_microphone_hides_the_bar_dims_the_key_and_drops_the_watches() {
    let mut rig = Rig::new();
    rig.listen();
    rig.send(Msg::Quit);
    let run = &rig.fake.speech.runs()[0];
    assert!(run.closed && !run.held, "the recording is wiped");
    assert_eq!(
        (rig.bar(), rig.lits().last()),
        (VoiceBar::Hidden, Some(&VoiceLit::Gone))
    );
    assert!(!rig.fake.field.watching() && !rig.fake.session.watching());
}

#[test]
fn nothing_is_handled_after_the_stop() {
    let mut rig = Rig::new();
    rig.send(Msg::Quit);
    let told = rig.heard().len();
    rig.key();
    rig.send(Msg::Open);
    rig.send(Msg::Quit);
    assert_eq!(rig.heard().len(), told);
    assert_eq!(rig.fake.speech.runs(), []);
}
