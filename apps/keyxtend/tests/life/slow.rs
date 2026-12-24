//! A copy that is still starting: it answers at once in its set time, then a new start ends it when it hangs, before
//! its hub exists or after, and what a slow one withheld is done once and answered once its loop runs.

use crate::rig::{Rig, watch};
use crate::second::{ENDS, begun};
use keyxtend::copy::{Session, Start, start};
use keyxtend::drain;
use keyxtend::hidden::Deletes;
use kx_module_api::Mono;
use kx_platform::ui::Command;
use kx_platform_fake::{FakeClock, FakeInstance};
use kx_ui::{Request, Starting, UiSettings, Wake};
use std::sync::Arc;
use std::time::Duration;

/// A clock that moves only when told.
pub fn still() -> FakeClock {
    FakeClock::new(Mono::default())
}

/// A start that begins now on `clock`, for the default set time.
pub fn starting(clock: &FakeClock) -> Starting {
    Starting::of(
        Arc::new(clock.clone()),
        &UiSettings::from_defaults().unwrap(),
    )
}

/// The default set time of a start.
fn set_time() -> Duration {
    Duration::from_millis(UiSettings::from_defaults().unwrap().start_wait_ms)
}

#[test]
fn a_copy_that_hangs_as_it_starts_is_ended_only_past_its_set_time() {
    for command in Command::ALL {
        for (has_hub, late) in [(false, false), (false, true), (true, false), (true, true)] {
            let told = format!("{command:?}, hub {has_hub}, late {late}");
            let (session, clock) = (FakeInstance::new(), still());
            let (_claim, relay) = begun(&session, &clock);
            let boot = Rig::new().load();
            if has_hub {
                relay.attach(&boot.hub);
            }
            if late {
                clock.advance(set_time());
            }
            let next = start(&session.clone(), command, ENDS, |_| {});
            assert_eq!(session.ends(), usize::from(late), "{told}");
            let runs = matches!(next, Start::Run { ended: true, .. });
            assert_eq!(runs, late && command != Command::Quit, "{told}");
            assert_eq!(matches!(next, Start::Done), !runs, "{told}");
        }
    }
}

#[test]
fn a_show_a_slow_start_withheld_is_answered_once_its_loop_runs() {
    let (session, clock) = (FakeInstance::new(), still());
    let (_claim, relay) = begun(&session, &clock);
    clock.advance(set_time());
    let mut boot = Rig::new().load();
    boot.start().unwrap();
    let wakes = watch(&boot.hub);
    let mut pauses = 0;
    let later = start(&session.clone(), Command::Show, ENDS, |_| {
        pauses += 1;
        match pauses {
            1 => relay.attach(&boot.hub),
            2 => boot.hub.caught_up(),
            _ => {}
        }
    });
    assert!(matches!(later, Start::Done));
    assert_eq!((pauses, session.ends()), (2, 0), "as its loop ran");
    let shows = |w: &Wake| *w == Wake::Show;
    let done = wakes.lock().unwrap().iter().copied().filter(shows).count();
    assert_eq!(done, 1, "carried out once");
    assert_eq!(session.sent(), [Command::Show]);
}

#[test]
fn a_quit_a_slow_start_withheld_ends_it_as_the_trays_quit_does() {
    let (session, clock) = (FakeInstance::new(), still());
    let (claim, relay) = begun(&session, &clock);
    clock.advance(set_time());
    let held = Session::new(claim);
    let mut left = Some(Rig::new().load());
    let later = start(&session.clone(), Command::Quit, ENDS, |_| {
        if let Some(boot) = left.take() {
            relay.attach(&boot.hub);
            assert_eq!(boot.requests.try_recv(), Ok(Request::Quit));
            assert!(boot.requests.try_recv().is_err(), "once");
            held.deafen();
            drain::release(&held, &Deletes::default());
        }
    });
    assert!(matches!(later, Start::Done));
    assert_eq!(session.ends(), 0, "it went by itself");
    assert_eq!(session.sent(), [Command::Quit]);
}
