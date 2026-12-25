//! The property of a text the bar alone holds: whatever else happens, no time that passes ends it.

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
}
