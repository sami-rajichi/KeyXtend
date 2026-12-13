use super::*;
use crate::testbus::{Fake, reply, serve};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use zbus::fdo;

/// How long a live test waits for the look a change brings; the look arrives in milliseconds.
const ARRIVES: Duration = Duration::from_secs(5);

#[test]
fn a_number_a_colour_and_a_wrapped_value_read_as_said() {
    assert_eq!(said(&Variant::U32(1)), Said::Number(1));
    let colour = Variant::from((0.1_f64, 0.2_f64, 0.3_f64));
    assert_eq!(said(&colour), Said::Colour([0.1, 0.2, 0.3]));
    let wrapped = Variant::Variant(Box::new(Variant::U32(2)));
    assert_eq!(said(&wrapped), Said::Number(2));
    assert_eq!(said(&Variant::from("dark")), Said::Other);
    assert_eq!(said(&Variant::from((1_u32, 2_u32, 3_u32))), Said::Other);
}

/// A portal on the test's bus whose `ReadAll` the `n`th time gives `says(n)`: a color-scheme with a blue accent, or
/// no answer.
fn portal(t: &'static Table, says: impl Fn(usize) -> Option<u32> + Send + 'static) -> Fake {
    let asked = AtomicUsize::new(0);
    serve(&t.portal.bus, move |conn, call| {
        let Some(scheme) = says(asked.fetch_add(1, Ordering::SeqCst)) else {
            let no = fdo::Error::Failed(String::new());
            zbus::block_on(conn.reply_dbus_error(&call.header(), no)).unwrap();
            return;
        };
        let mut keys = HashMap::new();
        keys.insert(t.keys.scheme.as_str(), Variant::U32(scheme));
        let blue = Variant::from((0.0_f64, 0.0_f64, 1.0_f64));
        keys.insert(t.keys.accent.as_str(), blue);
        let all = HashMap::from([(t.portal.namespace.as_str(), keys)]);
        reply(conn, call, &all);
    })
}

/// Sends `key` = `value` as the portal's change signal from `portal`.
fn change(t: &Table, portal: &Fake, key: &str, value: Variant<'_>) {
    let p = &t.portal;
    let said = (p.namespace.as_str(), key, value);
    let path = p.path.as_str();
    let (interface, member) = (p.interface.as_str(), p.changed.as_str());
    let emit = portal
        .0
        .emit_signal(None::<&str>, path, interface, member, &said);
    zbus::block_on(emit).unwrap();
}

/// A watch on `look` that hands over each look it tells.
fn watched(look: &LinuxLook) -> (WatchGuard, Receiver<SysLook>) {
    let (tell, heard) = mpsc::channel();
    let guard = look.watch(Box::new(move |l| {
        let _ = tell.send(l);
    }));
    (guard.unwrap(), heard)
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn the_look_reads_and_follows_the_portal() {
    let t = TABLE.as_ref().unwrap();
    let portal = portal(t, move |_| Some(t.values.dark));
    let look = LinuxLook::default();
    let now = look.read();
    assert!(now.dark);
    assert_eq!(now.accent.map(|a| a.on_dark), Some([0, 0, 255, u8::MAX]));
    let (_guard, heard) = watched(&look);
    change(t, &portal, &t.keys.scheme, Variant::U32(0));
    let told = heard.recv_timeout(ARRIVES).unwrap();
    assert!(
        !told.dark,
        "the change came through, and the same dark look was never told"
    );
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn the_watch_tells_the_look_it_reads_when_read_had_another() {
    let t = TABLE.as_ref().unwrap();
    let _portal = portal(t, move |n| Some(if n == 0 { 0 } else { t.values.dark }));
    let look = LinuxLook::default();
    assert!(!look.read().dark);
    let (_guard, heard) = watched(&look);
    assert!(heard.recv_timeout(ARRIVES).unwrap().dark);
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_watch_that_could_not_read_reads_every_key_at_the_next_change() {
    let t = TABLE.as_ref().unwrap();
    let portal = portal(t, move |n| (n > 0).then_some(t.values.dark));
    let look = LinuxLook::default();
    let (_guard, heard) = watched(&look);
    let green = Variant::from((0.0_f64, 1.0_f64, 0.0_f64));
    change(t, &portal, &t.keys.accent, green);
    let told = heard.recv_timeout(ARRIVES).unwrap();
    assert!(
        told.dark,
        "a change of accent alone never tells a dark desktop light"
    );
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn the_watch_leaves_the_bus_with_its_guard() {
    let t = TABLE.as_ref().unwrap();
    let _portal = portal(t, |_| None);
    let host = zbus::block_on(Builder::session().build()).unwrap();
    let before = names(&host);
    let (guard, _) = watched(&LinuxLook::default());
    let new: Vec<String> = names(&host)
        .into_iter()
        .filter(|n| !before.contains(n))
        .collect();
    assert_eq!(new.len(), 1, "the watch's own connection: {new:?}");
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .member("NameOwnerChanged")
        .add_arg(new[0].as_str())
        .build()
        .unwrap();
    let mut gone = zbus::block_on(MessageStream::for_match_rule(rule, &host, None)).unwrap();
    let (tell, left) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell.send(zbus::block_on(next(&mut gone)));
    });
    drop(guard);
    let signal = left.recv_timeout(ARRIVES).unwrap().unwrap();
    let (_, _, owner): (String, String, String) = signal.body().deserialize().unwrap();
    assert!(owner.is_empty(), "the watch's connection closed");
}

/// The unique names on the bus now, asked over `host`.
fn names(host: &Connection) -> Vec<String> {
    let bus = "org.freedesktop.DBus";
    let ask = host.call_method(
        Some(bus),
        "/org/freedesktop/DBus",
        Some(bus),
        "ListNames",
        &(),
    );
    let reply = zbus::block_on(ask).unwrap();
    let all: Vec<String> = reply.body().deserialize().unwrap();
    all.into_iter().filter(|n| n.starts_with(':')).collect()
}
