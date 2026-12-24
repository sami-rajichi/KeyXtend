//! A second copy's commands reach the running copy through the relay: in order when they come before the hub exists,
//! and straight to the hub after. Its Quit ends the running app as the tray's Quit does, and a copy started while the
//! running one ends waits for it, then runs, ending it first when it hangs past the wait and logging one line.

use crate::rig::{Rig, Wakes, watch};
use crate::slow::{starting, still};
use keyxtend::boot::Boot;
use keyxtend::copy::{Became, Reach, Session, Start, start};
use keyxtend::drain;
use keyxtend::hidden::Deletes;
use keyxtend::log::open;
use keyxtend::relay::Relay;
use kx_kernel::KernelSettings;
use kx_platform::ui::{Claim, Command, Instance};
use kx_platform_fake::{FakeClock, FakeInstance};
use kx_ui::{Hub, Request, SettingsWake, Wake};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One try, so a copy that does not listen fails at once.
const ONCE: Reach = Reach {
    tries: 1,
    wait: Duration::ZERO,
    ending: Duration::ZERO,
    kill_wait: Duration::ZERO,
};

/// One try, then a few more while the running copy ends, then the end of a copy stuck past them.
pub const ENDS: Reach = Reach {
    tries: 1,
    wait: Duration::from_millis(1),
    ending: Duration::from_millis(3),
    kill_wait: Duration::from_millis(1),
};

/// The running copy's claim, listening through a new relay as `main` does right after it claims; its start never ends.
fn running(session: &FakeInstance) -> (Box<dyn Claim>, Arc<Relay>) {
    begun(session, &still())
}

/// The same, with its start on `clock`.
pub fn begun(session: &FakeInstance, clock: &FakeClock) -> (Box<dyn Claim>, Arc<Relay>) {
    let Start::Run { mut claim, .. } = start(session, Command::Show, ONCE, |_| {}) else {
        panic!("the first copy runs");
    };
    let relay = Arc::new(Relay::started(Command::Show, false, starting(clock)));
    let heard = Arc::clone(&relay);
    claim.listen(Box::new(move |a| heard.hear(a))).unwrap();
    (claim, relay)
}

/// A later copy in `session` asking for `command`; true when the running copy took it.
fn later(session: &FakeInstance, command: Command) -> bool {
    matches!(start(&session.clone(), command, ONCE, |_| {}), Start::Done)
}

#[test]
fn commands_before_the_hub_wait_and_keep_their_order() {
    let session = FakeInstance::new();
    let (_claim, relay) = running(&session);
    assert!(later(&session, Command::Show) && later(&session, Command::Quit));
    let boot = Rig::new().load();
    let wakes = watch(&boot.hub);
    relay.attach(&boot.hub);
    assert_eq!(*wakes.lock().unwrap(), [Wake::Show], "Show went to the UI");
    assert_eq!(
        boot.requests.try_recv(),
        Ok(Request::Quit),
        "Quit to the app"
    );
}

#[test]
fn commands_after_the_hub_go_straight_to_it() {
    let session = FakeInstance::new();
    let (_claim, relay) = running(&session);
    let boot = Rig::new().load();
    let wakes = watch(&boot.hub);
    relay.attach(&boot.hub);
    assert!(later(&session, Command::Show));
    assert_eq!(*wakes.lock().unwrap(), [Wake::Show]);
    assert!(
        boot.requests.try_recv().is_err(),
        "nothing asked of the app"
    );
}

/// Each wake the Settings object hears once it is made on `hub`.
fn settings(hub: &Hub) -> Arc<Mutex<Vec<SettingsWake>>> {
    let woken = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&woken);
    hub.set_settings_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    woken
}

/// Settings' pinned button runs the program with `--settings`: a running copy opens the window.
#[test]
fn a_second_copys_settings_opens_settings_in_the_running_one() {
    let session = FakeInstance::new();
    let (_claim, relay) = running(&session);
    let boot = Rig::new().load();
    relay.attach(&boot.hub);
    let woken = settings(&boot.hub);
    assert!(later(&session, Command::Settings));
    assert_eq!(*woken.lock().unwrap(), [SettingsWake::Open]);
}

/// With no copy running it starts the app, whose windows come later than the ask.
#[test]
fn a_start_with_settings_opens_settings_once_its_window_can_be_made() {
    for (command, want) in [
        (Command::Settings, &[SettingsWake::Open][..]),
        (Command::Show, &[]),
    ] {
        let boot = Rig::new().load();
        let start = starting(&still());
        Relay::started(command, false, start).attach(&boot.hub);
        let woken = settings(&boot.hub);
        assert_eq!(*woken.lock().unwrap(), want, "{command:?}");
    }
}

#[test]
fn a_second_copys_quit_stops_the_running_app() {
    let session = FakeInstance::new();
    let (_claim, relay) = running(&session);
    let mut boot = Rig::new().load();
    boot.start().unwrap();
    let wakes = watch(&boot.hub);
    relay.attach(&boot.hub);
    let hub = Arc::clone(&boot.hub);
    let thread = drain::spawn(boot.kernel, Arc::clone(&hub), boot.requests, None, None).unwrap();
    assert!(later(&session, Command::Quit));
    thread.join().unwrap();
    assert_eq!(wakes.lock().unwrap().last(), Some(&Wake::End));
    assert!(!hub.quit(), "the queue ended");
}

/// A running copy in `session` whose kernel's thread has drained Quit: modules stopped, UI ended, session still held.
fn quit_drained(session: &FakeInstance) -> Session {
    let (claim, relay) = running(session);
    let held = Session::new(claim);
    let mut boot = Rig::new().load();
    boot.start().unwrap();
    relay.attach(&boot.hub);
    let hub = Arc::clone(&boot.hub);
    let ends = Some(held.clone());
    let thread = drain::spawn(boot.kernel, Arc::clone(&hub), boot.requests, None, ends).unwrap();
    assert!(hub.quit());
    thread.join().unwrap();
    held
}

#[test]
fn a_later_copy_waits_while_the_running_copy_ends_then_runs() {
    let session = FakeInstance::new();
    let mut ending = Some(quit_drained(&session));
    let later = start(&session.clone(), Command::Show, ENDS, |_| {
        if let Some(held) = ending.take() {
            drain::release(&held, &Deletes::default());
        }
    });
    assert!(
        matches!(later, Start::Run { ended: false, .. }),
        "it runs once the old copy let go"
    );
    assert!(session.sent().is_empty(), "no Show went to the ending copy");
    assert_eq!(session.ends(), 0);
}

#[test]
fn a_copy_stuck_after_quit_is_ended_and_a_fresh_one_runs() {
    let session = FakeInstance::new();
    let _stuck = quit_drained(&session);
    let later = start(&session.clone(), Command::Show, ENDS, |_| {});
    assert!(matches!(later, Start::Run { ended: true, .. }));
    assert_eq!(session.ends(), 1);
}

/// A running copy in `session` that drew and whose Qt loop runs, with its wakes; its kernel's thread does not drain
/// yet.
fn working(session: &FakeInstance) -> (Session, Boot, Wakes) {
    let (claim, relay) = running(session);
    let mut boot = Rig::new().load();
    boot.start().unwrap();
    let wakes = watch(&boot.hub);
    relay.attach(&boot.hub);
    boot.hub.caught_up();
    boot.hub.drew();
    (Session::new(claim), boot, wakes)
}

#[test]
fn a_show_the_qt_thread_carries_out_is_taken_and_one_it_never_does_ends_the_copy() {
    for hangs in [false, true] {
        let session = FakeInstance::new();
        let (_held, boot, wakes) = working(&session);
        let later = start(&session.clone(), Command::Show, ENDS, |_| {
            if !hangs && wakes.lock().unwrap().last() == Some(&Wake::Asked) {
                boot.hub.caught_up();
            }
        });
        assert_eq!(matches!(later, Start::Done), !hangs);
        assert_eq!(matches!(later, Start::Run { ended: true, .. }), hangs);
        assert_eq!(session.ends(), usize::from(hangs));
        assert_eq!(session.sent(), [Command::Show]);
    }
}

/// The keyboard goes while its module starts again on the kernel's thread, so no key types if that thread hangs there.
#[test]
fn with_no_keyboard_a_show_needs_the_kernels_thread_too() {
    for hangs in [false, true] {
        let session = FakeInstance::new();
        let (_held, boot, _wakes) = working(&session);
        let hub = Arc::clone(&boot.hub);
        hub.detach();
        let (mut works, _hung) = if hangs {
            (None, Some(boot))
        } else {
            (Some(boot), None)
        };
        let later = start(&session.clone(), Command::Show, ENDS, |_| {
            hub.caught_up();
            if let Some(boot) = works.take() {
                assert!(hub.quit(), "so the queue ends");
                drain::drain(boot.kernel, &hub, &boot.requests, None, None);
            }
        });
        assert_eq!(matches!(later, Start::Done), !hangs);
        assert_eq!(session.ends(), usize::from(hangs));
    }
}

#[test]
fn a_quit_the_kernel_carries_out_is_waited_for_and_one_it_never_does_ends_the_copy() {
    for hangs in [false, true] {
        let session = FakeInstance::new();
        let (held, boot, _wakes) = working(&session);
        let mut left = Some(boot);
        let later = start(&session.clone(), Command::Quit, ENDS, |_| {
            if let Some(boot) = left.take_if(|_| !hangs) {
                let ends = Some(held.clone());
                let kernel =
                    drain::spawn(boot.kernel, boot.hub, boot.requests, None, ends).unwrap();
                kernel.join().unwrap();
                drain::release(&held, &Deletes::default());
            }
        });
        assert!(matches!(later, Start::Done), "nothing starts either way");
        assert_eq!(session.ends(), usize::from(hangs));
        assert_eq!(session.sent(), [Command::Quit]);
        assert!(session.claim().is_ok(), "the session is free");
    }
}

#[test]
fn a_copy_that_ended_a_stuck_one_logs_one_line_with_no_values() {
    let rig = Rig::new();
    let settings = KernelSettings {
        log_level: "warn".to_owned(),
        log_max_mb: 1,
        ..KernelSettings::from_defaults().unwrap()
    };
    let files = rig.files();
    let log = open(&settings, &files).unwrap();
    let became = Became {
        listened: Ok(()),
        ended: true,
    };
    tracing::dispatcher::with_default(&log.dispatch, || became.tell());
    let text = std::fs::read_to_string(&files.log).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text}");
    assert!(lines[0].ends_with("was ended, so this one runs"), "{text}");
}
