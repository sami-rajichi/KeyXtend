//! Nobody named the box in front and the look before the upload got no answer, so it may be a password box: nothing is
//! sent. The local model writes the text, with no dots, or a note offers Try again; a box named by then goes as picked.

use super::guard::{arabic, local};
use super::*;
use kx_module_api::ports::FieldError;

/// The errors of a look that was made and got no answer.
const SILENT: [FieldError; 2] = [FieldError::TimedOut, FieldError::Refused];

/// Listens in `rig`, then the system names no box and the look before the upload fails with `error`.
fn unseen(rig: &mut Rig, error: FieldError) {
    rig.listen();
    rig.on(In::Field(FieldChange::UNSEEN));
    rig.on(In::Unseen(error));
}

#[test]
fn with_no_answer_the_local_model_writes_it_with_no_dots_and_nothing_is_sent() {
    for error in SILENT {
        let mut rig = Rig::cloud();
        unseen(&mut rig, error);
        let out = rig.hand_over();
        assert_eq!(uploads(&out), [], "{error:?}");
        assert_eq!(calls(&out), [RunCall::Stop, RunCall::Again(local())]);
        assert_eq!((rig.shown(), rig.mark()), (VoiceBar::Transcribing, None));
        let out = rig.write(&["bonjour"]);
        assert!(ask(&out).is_some());
        assert_eq!(text(&rig.shown()).as_deref(), Some("bonjour"), "no dots");
    }
}

#[test]
fn with_no_answer_and_no_local_model_a_note_offers_try_again_which_sends_once_the_box_is_named() {
    let mut rig = arabic();
    unseen(&mut rig, FieldError::TimedOut);
    let download = LocalUse::Download { bytes: BYTES };
    let want = cloud_note(CloudWhy::Unseen, download, true);
    assert_eq!(uploads(&rig.hand_over()), []);
    assert_eq!(rig.shown(), want, "it says why, and names no password box");
    rig.on(In::Unseen(FieldError::TimedOut));
    assert_eq!(uploads(&rig.bar(BarButton::Again)), [], "still no answer");
    assert_eq!(rig.shown(), want);
    rig.field(FieldKind::Text, BOX);
    assert_eq!(uploads(&rig.bar(BarButton::Again)).len(), 1);
}

#[test]
fn a_named_box_or_a_watch_that_does_not_run_goes_to_the_service_as_before() {
    let terminal = FieldChange {
        kind: FieldKind::Unknown,
        box_id: BOX,
    };
    let none = FieldChange {
        kind: FieldKind::None,
        box_id: 0,
    };
    for (told, error) in [
        (terminal, FieldError::TimedOut),
        (none, FieldError::TimedOut),
        (FieldChange::UNSEEN, FieldError::Unavailable),
    ] {
        let mut rig = Rig::cloud();
        rig.listen();
        rig.on(In::Field(told));
        rig.on(In::Unseen(error));
        assert_eq!(uploads(&rig.hand_over()).len(), 1, "{told:?} {error:?}");
    }
}
