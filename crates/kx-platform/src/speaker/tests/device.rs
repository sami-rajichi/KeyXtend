//! A device that goes or changes while the user types: a pool built only partly, a voice that cannot be replaced, and an
//! engine that died with its device. The next key sounds as soon as a device takes it.

use super::fake::{Call, Part};
use super::{DROP, KEY, LOST, NONE, mixer, ms, rebuilt, warns};
use crate::speaker::Warn;

#[test]
fn a_pool_built_only_partly_gives_back_each_part_it_made_and_the_next_play_builds_afresh() {
    let (mut mixer, world) = mixer(2);
    world.state().voices.extend([None, None, None, Some(NONE)]);
    mixer.play(KEY, 1.0, ms(0));
    let parts = [Part::Engine, Part::Master]
        .into_iter()
        .chain((1..=3).map(Part::Voice));
    let mut want: Vec<Call> = parts.map(Call::Make).collect();
    want.push(Call::NoVoice);
    // The pool under way goes first, then the whole one, the master and the engine.
    let back = [3, 1, 2].map(|n| Call::Gone(Part::Voice(n)));
    want.extend(back);
    want.extend([Part::Master, Part::Engine].map(Call::Gone));
    want.push(Call::Warn(Warn::Open, Some(-2)));
    assert_eq!(world.take(), want);
    assert_eq!(mixer.wait(ms(0)), None, "no engine, no timer");
    mixer.play(DROP, 1.0, ms(1));
    let calls = world.take();
    assert_eq!(calls.last(), Some(&Call::Play(6, 1.0)), "{calls:?}");
}

#[test]
fn a_replacement_voice_that_fails_rebuilds_the_engine_and_the_key_sounds() {
    for fault in [LOST, NONE] {
        let (mut mixer, world) = mixer(1);
        mixer.play(KEY, 1.0, ms(0));
        world.take();
        world.state().voices.push_back(Some(fault));
        mixer.play(KEY, 1.0, ms(1));
        let mut want = vec![Call::NoVoice];
        want.extend(rebuilt(1, 2));
        want.extend([Call::Start, Call::Play(3, 1.0)]);
        assert_eq!(world.take(), want, "{fault:?}");
    }
}

#[test]
fn an_engine_that_died_with_its_device_never_costs_a_key_its_sound_whatever_code_it_gives() {
    let (mut mixer, world) = mixer(1);
    mixer.play(KEY, 1.0, ms(0));
    for (id, voice, t) in [(DROP, 4, 20), (KEY, 5, 40), (KEY, 7, 60)] {
        world.take();
        world.state().busy.clear();
        world.state().dead = Some(NONE);
        mixer.play(id, 1.0, ms(t));
        let calls = world.take();
        assert_eq!(calls.last(), Some(&Call::Play(voice, 1.0)), "{calls:?}");
        assert!(warns(calls).is_empty(), "nothing is lost, so nothing warns");
    }
}
