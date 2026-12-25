//! When a later copy's command is answered: at once in the set time of a start, then only by the Qt thread that carried
//! it out, with no keyboard only by the app's thread after that, and never by the hub for Quit.

use crate::Rig;
use kx_module_api::Mono;
use kx_platform::ui::{Answer, Asked, Command};
use kx_platform_fake::FakeClock;
use kx_ui::{Hub, Request, Starting, Wake};
use proptest::collection::vec;
use proptest::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The shortest step of the fake clock.
const TICK: Duration = Duration::from_micros(1);

/// Asks `hub` for `command` as a later copy does; counts its answers.
fn ask(hub: &Hub, command: Command) -> Arc<AtomicUsize> {
    let given = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&given);
    let answer = Answer::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
    });
    hub.asked(Asked { command, answer });
    given
}

/// How many answers came.
fn count(given: &AtomicUsize) -> usize {
    given.load(Ordering::SeqCst)
}

/// Begins `hub`'s start; its clock, and the set time.
fn begin(hub: &Hub) -> (FakeClock, Duration) {
    let (clock, settings) = (FakeClock::new(Mono::default()), hub.settings());
    hub.starts(Starting::of(Arc::new(clock.clone()), &settings));
    (clock, Duration::from_millis(settings.start_wait_ms))
}

#[test]
fn a_copy_still_starting_answers_every_command_at_once() {
    let rig = Rig::new();
    let (clock, limit) = begin(&rig.hub);
    clock.advance(limit.saturating_sub(TICK));
    for command in Command::ALL {
        assert_eq!(count(&ask(&rig.hub, command)), 1, "{command:?}");
    }
    assert_eq!(rig.wakes(), [Wake::Show], "and Show went to the UI");
    assert_eq!(rig.requests.try_recv(), Ok(Request::Quit), "Quit too");
}

#[test]
fn past_its_set_time_a_start_answers_only_what_it_carried_out() {
    let (rig, _face, _host) = Rig::with_face();
    let (clock, limit) = begin(&rig.hub);
    clock.advance(limit);
    let show = ask(&rig.hub, Command::Show);
    let quit = ask(&rig.hub, Command::Quit);
    assert_eq!((count(&show), count(&quit)), (0, 0), "it may hang");
    assert_eq!(rig.wakes(), [Wake::Show, Wake::Asked]);
    assert_eq!(rig.requests.try_recv(), Ok(Request::Quit), "still done");
}

#[test]
fn the_keyboards_first_frame_ends_the_start_before_its_set_time() {
    let (rig, _face, _host) = Rig::with_face();
    begin(&rig.hub);
    rig.hub.caught_up();
    let early = ask(&rig.hub, Command::Show);
    assert_eq!(count(&early), 1, "Qt's loop alone shows no keyboard yet");
    rig.hub.drew();
    let show = ask(&rig.hub, Command::Show);
    assert_eq!(count(&show), 0);
    rig.hub.caught_up();
    assert_eq!((count(&early), count(&show)), (1, 1));
}

#[test]
fn windows_made_again_are_a_start_with_its_own_set_time() {
    let (rig, _face, _host) = Rig::with_face();
    let (clock, limit) = begin(&rig.hub);
    rig.hub.drew();
    clock.advance(limit * 2);
    rig.hub.drop_waker();
    clock.advance(limit.saturating_sub(TICK));
    assert_eq!(count(&ask(&rig.hub, Command::Show)), 1, "a new start");
    clock.advance(TICK);
    let late = ask(&rig.hub, Command::Show);
    assert_eq!(count(&late), 0, "they never came");
    rig.hub.caught_up();
    assert_eq!(count(&late), 1);
}

#[test]
fn once_the_qt_thread_ran_it_answers_what_it_carried_out() {
    let (rig, _face, _host) = Rig::with_face();
    rig.hub.caught_up();
    let show = ask(&rig.hub, Command::Show);
    let settings = ask(&rig.hub, Command::Settings);
    assert_eq!((count(&show), count(&settings)), (0, 0));
    let wakes = rig.wakes();
    assert_eq!(wakes, [Wake::Show, Wake::Asked, Wake::Asked]);
    rig.hub.caught_up();
    rig.hub.caught_up();
    assert_eq!((count(&show), count(&settings)), (1, 1), "once each");
    assert!(rig.requests.try_recv().is_err(), "a key types, so no more");
}

/// The app's thread takes the keyboard away while it starts its module again, and may hang there.
#[test]
fn with_no_keyboard_the_apps_thread_must_answer_too() {
    let (rig, _face, _host) = Rig::with_face();
    rig.hub.caught_up();
    rig.hub.detach();
    let show = ask(&rig.hub, Command::Show);
    rig.hub.alive();
    assert_eq!(count(&show), 0, "the Qt thread did not do its part yet");
    rig.hub.caught_up();
    assert_eq!(count(&show), 0, "no key types, so this is not enough");
    assert_eq!(rig.requests.try_recv(), Ok(Request::Alive));
    rig.hub.alive();
    assert_eq!(count(&show), 1);
}

#[test]
fn after_a_quit_nobody_took_the_qt_thread_alone_answers_nothing() {
    let (rig, _face, _host) = Rig::with_face();
    rig.hub.caught_up();
    assert!(rig.hub.quit(), "the tray's Quit");
    let show = ask(&rig.hub, Command::Show);
    rig.hub.caught_up();
    assert_eq!(count(&show), 0, "a kernel that hangs never ends it");
    assert_eq!(rig.requests.try_recv(), Ok(Request::Quit));
    assert!(rig.requests.try_recv().is_err(), "Quit stays the last");
}

#[test]
fn quit_is_never_answered_by_the_hub_once_the_app_runs() {
    let (rig, _face, _host) = Rig::with_face();
    rig.hub.caught_up();
    let quit = ask(&rig.hub, Command::Quit);
    assert_eq!(rig.requests.try_recv(), Ok(Request::Quit));
    rig.hub.caught_up();
    assert_eq!(count(&quit), 0, "a hanging kernel shows");
    assert_eq!(rig.wakes(), []);
}

#[test]
fn windows_made_again_answer_what_the_last_ones_owed() {
    let (rig, _face, _host) = Rig::with_face();
    rig.hub.caught_up();
    let before = ask(&rig.hub, Command::Show);
    rig.wakes();
    rig.hub.drop_waker();
    let between = ask(&rig.hub, Command::Show);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    rig.hub
        .set_waker(Box::new(move |w| log.lock().unwrap().push(w)));
    assert_eq!(*seen.lock().unwrap(), [Wake::Show, Wake::Asked]);
    assert_eq!((count(&before), count(&between)), (0, 0), "not yet run");
    rig.hub.caught_up();
    assert_eq!((count(&before), count(&between)), (1, 1));
}

/// What happens to a copy that later copies ask.
#[derive(Clone, Copy, Debug)]
enum Turn {
    Ask(Command),
    /// Half the set time passes.
    Passes,
    Drew,
    Runs,
    /// Its windows are made again.
    Again,
}

fn turn() -> impl Strategy<Value = Turn> {
    prop_oneof![
        3 => prop_oneof![Just(Command::Show), Just(Command::Settings)].prop_map(Turn::Ask),
        2 => Just(Turn::Passes),
        1 => Just(Turn::Drew),
        2 => Just(Turn::Runs),
        1 => Just(Turn::Again),
    ]
}

proptest! {
    /// Whatever the order, each Show is carried out once, each command is answered once, and at once only in a start.
    #[test]
    fn each_command_is_done_once_and_answered_once(turns in vec(turn(), 0..24)) {
        let (rig, _face, _host) = Rig::with_face();
        let (clock, limit) = begin(&rig.hub);
        let (mut halves, mut drew, mut shows) = (0, false, 0);
        let mut asked = Vec::new();
        for t in turns {
            match t {
                Turn::Ask(command) => {
                    let given = ask(&rig.hub, command);
                    prop_assert_eq!(count(&given), usize::from(!drew && halves < 2));
                    shows += usize::from(command == Command::Show);
                    asked.push(given);
                }
                Turn::Passes => {
                    clock.advance(limit / 2);
                    halves += 1;
                }
                Turn::Drew => {
                    rig.hub.drew();
                    drew = true;
                }
                Turn::Runs => rig.hub.caught_up(),
                Turn::Again => {
                    rig.hub.drop_waker();
                    let log = Arc::clone(&rig.wakes);
                    rig.hub.set_waker(Box::new(move |w| log.lock().unwrap().push(w)));
                    (halves, drew) = (0, false);
                }
            }
        }
        rig.hub.caught_up();
        prop_assert!(asked.iter().all(|given| count(given) == 1));
        let done = rig.wakes().iter().filter(|w| **w == Wake::Show).count();
        prop_assert_eq!(done, shows);
    }
}
