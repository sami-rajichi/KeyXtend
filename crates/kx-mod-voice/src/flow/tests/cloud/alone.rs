//! Try again on a cloud dictation whose text only the bar holds: when no new text comes, for whatever reason, the bar
//! that was there comes back in place of the cloud's note.

use super::*;
use kx_module_api::ports::BarText;

/// How a Try again ends with no text.
type End = fn(&mut Rig) -> Vec<Out>;

/// Each end once the speech went to the service again.
const ENDS: [(&str, End); 7] = [
    ("no network", |rig| rig.fail(CloudFault::Network)),
    ("Cancel", |rig| rig.bar(BarButton::Cancel)),
    ("nothing written", |rig| rig.reply(&[])),
    ("silence", |rig| rig.sent(Sent::Silent)),
    ("a dead job", |rig| {
        rig.sent(Sent::Speech(SpeechError::Gone))
    }),
    ("a fault", |rig| {
        rig.sent(Sent::Speech(SpeechError::Internal))
    }),
    ("the key went", |rig| {
        rig.book.1.get_mut("fr").unwrap().key = false;
        rig.on(In::Keys)
    }),
];

/// A rig whose French text came from Groq, went into no box and is kept nowhere.
fn alone() -> Rig {
    let mut rig = Rig::cloud();
    rig.book.4 = false;
    rig.field(FieldKind::None, 0);
    rig.listen();
    rig.hand_over();
    rig.reply(&["bonjour Maya"]);
    rig
}

/// The text is on `rig`'s bar with the line that says it is only here, and Copy gives it.
fn back(rig: &mut Rig, why: &str) {
    let VoiceBar::Text(BarText { hint, .. }) = rig.shown() else {
        panic!("{why}: no Text bar: {:?}", rig.shown());
    };
    assert_eq!(hint, Some(BarHint::NoFieldHere), "{why}");
    let want = Out::Copy(secret("bonjour Maya"));
    assert!(rig.bar(BarButton::Copy).contains(&want), "{why}");
    assert_eq!(rig.flow.deadline(), None, "{why}: nothing ends it");
}

#[test]
fn a_try_again_that_fails_brings_the_only_text_back() {
    for (why, end) in ENDS {
        let mut rig = alone();
        assert_eq!(uploads(&rig.again()).len(), 1, "{why}");
        assert_eq!(rig.shown(), VoiceBar::Transcribing, "{why}");
        assert!(ask(&end(&mut rig)).is_none(), "{why}");
        back(&mut rig, why);
    }
}

#[test]
fn one_that_may_not_be_sent_leaves_the_only_text_where_it_is() {
    let mut keyless = alone();
    keyless.book.1.get_mut("fr").unwrap().key = false;
    let mut nothing = alone();
    nothing.book.1.clear();
    let none = Err(Lack::Missing { bytes: BYTES });
    nothing.book.0.insert("fr".into(), none);
    for (mut rig, why) in [(keyless, "no key"), (nothing, "no model either")] {
        assert_eq!(uploads(&rig.again()), [], "{why}");
        back(&mut rig, why);
    }
}
