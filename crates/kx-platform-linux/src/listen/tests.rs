use super::*;
use zbus::MatchRule;
use zbus::connection::Builder;
use zbus::message::Type;

/// The thread name these tests start.
const NAME: &str = "kx-listen-test";
/// A wait long enough for any test machine.
const LONG: Duration = Duration::from_secs(30);
/// The code a late start gives.
const LOST: i32 = -1;
/// The interface and path the stand-in signals use.
const INTERFACE: &str = "org.keyxtend.Test";
const PATH: &str = "/org/keyxtend/Test";

/// A gate a worker waits at until the test opens it, so no test sleeps.
fn gate() -> (SyncSender<()>, Receiver<()>) {
    mpsc::sync_channel(1)
}

fn session() -> Connection {
    zbus::block_on(Builder::session().build()).expect("a session bus")
}

/// Whether the bus still knows `name`, asked over `conn`.
fn on_bus(conn: &Connection, name: &str) -> bool {
    let (bus, path, asked) = ("org.freedesktop.DBus", "/org/freedesktop/DBus", (name,));
    let ask = conn.call_method(Some(bus), path, Some(bus), "NameHasOwner", &asked);
    let reply = zbus::block_on(ask).unwrap();
    let body = reply.body();
    body.deserialize().unwrap()
}

#[test]
fn within_gives_the_work_s_answer_and_none_when_it_is_late() {
    assert_eq!(within(NAME, LONG, || 7), Some(7));
    let (open, wait) = gate();
    let late = within(NAME, Duration::ZERO, move || wait.recv().is_ok());
    assert_eq!(late, None);
    open.send(()).unwrap();
}

#[test]
fn a_start_gives_the_hold_or_the_thread_s_error() {
    let started = start(NAME, LONG, LOST, |_: &Hold, told: &Told<i32>| {
        told.send(Ok(())).unwrap();
    });
    assert!(started.is_ok_and(|hold| hold.conn().is_none()));
    let failed = start(NAME, LONG, LOST, |_: &Hold, told: &Told<i32>| {
        told.send(Err(-5)).unwrap();
    });
    assert_eq!(failed.err(), Some(-5));
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_thread_that_joins_after_its_owner_gave_up_is_told_to_close() {
    let (open, wait) = gate();
    let (said, heard) = mpsc::sync_channel(1);
    let late = start(NAME, Duration::ZERO, LOST, move |hold, _: &Told<i32>| {
        wait.recv().unwrap();
        let conn = session();
        said.send(hold.keep(&conn)).unwrap();
    });
    assert_eq!(late.err(), Some(LOST));
    open.send(()).unwrap();
    assert_eq!(heard.recv(), Ok(false));
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_hold_closes_the_connection_it_kept_and_keeps_no_other() {
    let (conn, asker) = (session(), session());
    let name = conn.unique_name().unwrap().to_string();
    let hold = Hold::default();
    assert!(hold.keep(&conn));
    assert!(hold.conn().is_some());
    hold.close();
    assert!(hold.conn().is_none());
    assert!(!on_bus(&asker, &name), "the connection left the bus");
    assert!(!hold.keep(&asker), "a closed hold takes no other");
}

/// A stream of the test signal `member` on `conn`.
fn stream(conn: &Connection, member: &'static str) -> MessageStream {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(INTERFACE)
        .member(member)
        .build()
        .unwrap();
    zbus::block_on(MessageStream::for_match_rule(rule, conn, None)).unwrap()
}

/// The member of the next message either stream gives.
fn heard(a: &mut MessageStream, b: &mut MessageStream) -> Option<String> {
    let msg = zbus::block_on(either(a, b))?;
    Some(msg.header().member()?.to_string())
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn either_hears_each_stream_and_ends_with_its_connection() {
    let (conn, other) = (session(), session());
    let (mut one, mut two) = (stream(&conn, "One"), stream(&conn, "Two"));
    let emit = |member: &str| {
        let sent = other.emit_signal(None::<&str>, PATH, INTERFACE, member, &());
        zbus::block_on(sent).unwrap();
    };
    emit("Two");
    assert_eq!(heard(&mut one, &mut two).as_deref(), Some("Two"));
    emit("One");
    assert_eq!(heard(&mut one, &mut two).as_deref(), Some("One"));
    zbus::block_on(conn.close()).unwrap();
    assert_eq!(heard(&mut one, &mut two), None);
}
