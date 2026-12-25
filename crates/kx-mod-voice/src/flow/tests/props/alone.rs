//! The properties of a text the bar alone holds: whatever else happens, no time that passes ends it, and nothing but the
//! person, a lock or a sleep takes it from the bar with no newer text there.

use super::*;

/// How often a step only lets time pass, against one of any other kind.
const WAITS: u32 = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn no_time_ends_a_text_that_only_the_bar_holds(
        steps in vec(prop_oneof![WAITS => (0..MAX_WAIT_MS).prop_map(Step::Wait), 1 => step()], 1..MAX_STEPS),
    ) {
        let mut rig = Rig::new();
        rig.book.4 = false;
        let first = outs::ask(&rig.dictate("bonjour Maya")).unwrap();
        answer(&mut rig, &first, false);
        let mut ask = Some(first);
        for step in &steps {
            let before = rig.shown();
            let alone = matches!(&before, VoiceBar::Text(text)
                if matches!(text.hint, Some(BarHint::NoFieldHere | BarHint::StoppedHere)));
            let out = act(&mut rig, step, ask.as_ref());
            ask = outs::ask(&out).or(ask);
            if alone && matches!(step, Step::Wait(_)) {
                prop_assert_eq!(rig.shown(), before, "a text nobody kept went by itself");
            }
        }
    }

    #[test]
    fn only_the_person_a_lock_or_a_newer_text_takes_it_from_the_bar(
        steps in vec(prop_oneof![WAITS => Just(Step::Again), WAITS => step()], 1..MAX_STEPS),
    ) {
        let mut rig = Rig::new();
        rig.book.4 = false;
        rig.field(FieldKind::None, 0);
        rig.dictate("bonjour Maya");
        for step in &steps {
            if ends(step) {
                break;
            }
            act(&mut rig, step, None);
            match rig.shown() {
                VoiceBar::Transcribing => {}
                VoiceBar::Text(text) if text.text != VoiceText::Masked => {}
                VoiceBar::Text(_) => break,
                gone => prop_assert!(false, "{step:?} left {gone:?}"),
            }
        }
    }
}

/// True for what may end a text by itself: a new dictation or Compare's recording, Close, a lock or a sleep, the feature
/// turned off, or Quit.
fn ends(step: &Step) -> bool {
    match step {
        Step::Key | Step::Quit | Step::On(false) => true,
        Step::Bar(button) | Step::Late(button, _) => *button == BarButton::Close,
        Step::Session(note) => note.away(),
        Step::Lend(lend) => *lend != Lend::Off,
        _ => false,
    }
}
