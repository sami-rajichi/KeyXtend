//! The away watch against a stand-in logind on the test's own bus: it finds the session's real path through the alias,
//! tells this session's lock flag and the sleep signal, and ignores another session's lock.

use super::*;
use crate::away::logind::{Line, LinuxAway};
use crate::testbus::{Fake, member, reply, serve};
use kx_module_api::ports::{SessionError, SessionRun, SessionWatch};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use zbus::{ObjectPath, Variant};

/// How long a test waits for a note; one arrives in milliseconds.
const ARRIVES: Duration = Duration::from_secs(5);
/// The stand-in's session id, and the path of another user's session.
const ID: &str = "c7";
const OTHER: &str = "/org/freedesktop/login1/session/c9";

/// The table, which the shipped one is.
fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

/// This session's real path, as the stand-in answers it.
fn own_path() -> String {
    format!("{}/session/{ID}", table().logind.manager)
}

/// A logind on the test's bus: `Get` answers the session's id and `GetSession` its real path.
fn logind() -> Fake {
    let t = table();
    serve(&t.logind.bus, move |conn, call| {
        if member(call) == t.properties.get {
            reply(conn, call, &Variant::from(ID));
        } else {
            let path = own_path();
            reply(conn, call, &ObjectPath::try_from(path.as_str()).unwrap());
        }
    })
}

/// Sends a change of the lock flag to `locked` for the session at `path`.
fn lock(fake: &Fake, path: &str, locked: bool) {
    let (t, changed) = (
        table(),
        HashMap::from([(table().properties.locked.as_str(), Variant::from(locked))]),
    );
    let body = (t.logind.session.as_str(), changed, Vec::<String>::new());
    let (iface, signal) = (
        t.properties.interface.as_str(),
        t.properties.changed.as_str(),
    );
    zbus::block_on(fake.0.emit_signal(None::<&str>, path, iface, signal, &body)).unwrap();
}

/// Sends the sleep signal, before (`true`) or after a sleep.
fn sleep(fake: &Fake, start: bool) {
    let (l, body) = (&table().logind, (start,));
    let sent = fake.0.emit_signal(
        None::<&str>,
        l.manager.as_str(),
        l.manager_interface.as_str(),
        l.sleep.as_str(),
        &body,
    );
    zbus::block_on(sent).unwrap();
}

/// A running watch that hands over each note it tells.
fn watched() -> (Box<dyn SessionRun>, Receiver<SessionNote>) {
    let (tell, heard) = mpsc::channel();
    let run = LinuxAway::on(Line::Test).watch(Box::new(move |n| {
        let _ = tell.send(n);
    }));
    (run.unwrap(), heard)
}

#[test]
#[ignore = "needs its own session bus; run as testbus says"]
fn this_sessions_lock_and_the_sleep_signal_are_told_in_order() {
    let fake = logind();
    let (_run, heard) = watched();
    // Locks and sleeps come on two streams, so each note is heard before the next signal goes.
    let told = || heard.recv_timeout(ARRIVES);
    lock(&fake, OTHER, true);
    lock(&fake, &own_path(), true);
    assert_eq!(told(), Ok(SessionNote::Locked));
    sleep(&fake, true);
    assert_eq!(told(), Ok(SessionNote::Sleeping));
    sleep(&fake, false);
    assert_eq!(told(), Ok(SessionNote::Woke));
    lock(&fake, &own_path(), false);
    assert_eq!(told(), Ok(SessionNote::Unlocked));
}

#[test]
#[ignore = "needs its own session bus; run as testbus says"]
fn without_logind_the_watch_is_unavailable_and_a_dropped_run_tells_nothing_more() {
    let none = LinuxAway::on(Line::Test).watch(Box::new(|_| {}));
    assert_eq!(none.err(), Some(SessionError::Unavailable));
    let fake = logind();
    let (run, heard) = watched();
    drop(run);
    lock(&fake, &own_path(), true);
    assert!(heard.recv_timeout(Duration::from_millis(300)).is_err());
}
