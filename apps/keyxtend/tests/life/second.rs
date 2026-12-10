//! A second copy's commands reach the running copy through the relay: in order when they come before the hub exists,
//! and straight to the hub after. Its Quit ends the running app as the tray's Quit does, and a copy started while the
//! running one ends waits for it, then runs, ending it first when it stays stuck past the wait and logging one line.

use crate::rig::{Rig, watch};
use keyxtend::copy::{Became, Reach, Session, Start, start};
use keyxtend::drain;
use keyxtend::hidden::Deletes;
use keyxtend::log::open;
use keyxtend::relay::Relay;
use kx_kernel::KernelSettings;
use kx_platform::ui::{Claim, Command};
use kx_platform_fake::FakeInstance;
use kx_ui::{Request, Wake};
use std::sync::Arc;
use std::time::Duration;

/// One try, so a copy that does not listen fails at once.
const ONCE: Reach = Reach {
    tries: 1,
    wait: Duration::ZERO,
    ending: Duration::ZERO,
    kill_wait: Duration::ZERO,
};

/// One try, then a few more while the running copy ends, then the end of a copy stuck past them.
const ENDS: Reach = Reach {
    tries: 1,
    wait: Duration::from_millis(1),
    ending: Duration::from_millis(3),
    kill_wait: Duration::from_millis(1),
};

/// The running copy's claim, listening through a new relay as `main` does right after it claims.
fn running(session: &FakeInstance) -> (Box<dyn Claim>, Arc<Relay>) {
    let Start::Run { mut claim, .. } = start(session, Command::Show, ONCE, |_| {}) else {
        panic!("the first copy runs");
    };
    let relay = Arc::new(Relay::default());
    let heard = Arc::clone(&relay);
    claim.listen(Box::new(move |c| heard.hear(c))).unwrap();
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
