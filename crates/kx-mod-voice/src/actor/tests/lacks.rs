//! A dictated text the keyboard cannot finish, as Wayland has no key for a character: what is left goes to the
//! clipboard history once, and Undo insert erases both parts. A refusal, or no answer, types nothing again.

use kx_module_api::ports::{BarButton, FieldKind, TextDone, VoiceBar, VoiceClick};

use super::Msg;
use super::rig::Rig;

/// A rig that spoke "le cœur bat", of which the keyboard typed the first `typed` characters and had no key for the next.
fn cut(typed: u32) -> Rig {
    let mut rig = Rig::new();
    rig.speak("le cœur bat");
    stop(&mut rig, typed);
    rig
}

/// The keyboard answers the last text: `count` characters typed, then one it has no key for.
fn stop(rig: &mut Rig, count: u32) {
    let round = rig.asks().last().unwrap().round;
    rig.send(Msg::Typed(TextDone {
        round,
        count,
        ok: false,
        lacks: true,
    }));
}

/// The texts handed to the clipboard history.
fn pasted(rig: &Rig) -> Vec<String> {
    let text = |p: &kx_module_api::ports::PasteText| p.text.expose().as_str().to_owned();
    rig.pastes().iter().map(text).collect()
}

/// True when the bar shows a text whose Undo insert can act.
fn undo(rig: &Rig) -> bool {
    matches!(rig.bar(), VoiceBar::Text(text) if text.undo)
}

#[test]
fn what_is_left_is_pasted_and_undo_erases_both_parts() {
    for (typed, left) in [(4, "œur bat "), (0, "le cœur bat ")] {
        let mut rig = cut(typed);
        assert_eq!(pasted(&rig), [left]);
        assert!(!undo(&rig), "Undo waits for the paste");
        rig.pasted(true);
        assert!(undo(&rig));
        rig.act(VoiceClick::Bar(BarButton::Undo));
        assert_eq!(rig.asks().last().unwrap().erase, 12);
    }
}

#[test]
fn a_rest_the_clipboard_history_refuses_or_leaves_is_not_typed_again() {
    for late in [false, true] {
        let mut rig = cut(4);
        if late {
            rig.advance(rig.actor.settings().paste_wait());
        } else {
            rig.pasted(false);
        }
        assert_eq!(
            (rig.asks().len(), rig.pastes().len()),
            (1, 1),
            "late: {late}"
        );
        assert!(matches!(rig.bar(), VoiceBar::Text(t) if t.hint.is_some()));
    }
}

#[test]
fn a_password_boxs_rest_is_never_pasted() {
    let mut rig = Rig::new();
    rig.fake.field.focus(FieldKind::Password);
    rig.pump();
    rig.speak("cœur");
    stop(&mut rig, 1);
    assert!(rig.pastes().is_empty());
    assert_eq!(rig.asks().len(), 1);
}
