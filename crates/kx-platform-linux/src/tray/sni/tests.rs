//! The item on the test's own bus, with a stand-in watcher and a host that reads it as KDE's panel and GNOME's
//! `AppIndicator` extension do. Run under dbus-run-session.

use super::*;
use crate::listen::next;
use crate::testbus::{Fake, member, serve};
use kx_module_api::ports::Point;
use kx_platform::ui::TrayEvent;
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream, OwnedVariant, Variant};

/// How long a live test waits for a message that comes in milliseconds.
const ARRIVES: Duration = Duration::from_secs(5);

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

fn picture(red: u8) -> TrayImage {
    TrayImage::new(2, 1, vec![red, 0, 0, 255, 0, 0, 255, 128]).unwrap()
}

/// A stand-in watcher that hands over each register's sender and path.
fn watcher() -> (Fake, Receiver<(String, String)>) {
    let t = table();
    let (tell, heard) = mpsc::channel();
    let conn = serve(&t.watcher.bus, move |_, call| {
        if member(call) == t.watcher.register {
            let sender = call
                .header()
                .sender()
                .map(ToString::to_string)
                .unwrap_or_default();
            let (path,): (String,) = call.body().deserialize().unwrap();
            drop(tell.send((sender, path)));
        }
    });
    (conn, heard)
}

/// A host's call to the item at `to`.
fn ask<B>(
    host: &Connection,
    to: &str,
    interface: &str,
    method: &str,
    body: &B,
) -> zbus::Result<Message>
where
    B: serde::Serialize + zbus::DynamicType,
{
    let path = table().item.path.as_str();
    zbus::block_on(host.call_method(Some(to), path, Some(interface), method, body))
}

/// The first signal `rule` matches on `host`, waited for on a thread of its own.
fn first_signal(host: &Connection, rule: MatchRule<'static>) -> Receiver<Message> {
    let mut stream = zbus::block_on(MessageStream::for_match_rule(rule, host, None)).unwrap();
    let (tell, heard) = mpsc::channel();
    thread::spawn(move || {
        if let Some(msg) = zbus::block_on(next(&mut stream)) {
            drop(tell.send(msg));
        }
    });
    heard
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn without_a_watcher_the_item_waits_and_registers_when_one_starts() {
    let shown = LinuxTray.show(&picture(255), "KeyXtend", Box::new(|_| {}));
    let icon = shown.expect("the item waits for a watcher");
    let (_watcher, registered) = watcher();
    let (_, path) = registered.recv_timeout(ARRIVES).unwrap();
    assert_eq!(path, table().item.path);
    drop(icon);
}

/// Reads the item at `item` as a host does: its picture, its title and its description.
fn read_item(host: &Connection, item: &str) {
    let t = table();
    let (props, interface) = (t.std.properties.as_str(), t.item.interface.as_str());
    let all = ask(host, item, props, &t.std.get_all, &(interface,)).unwrap();
    let all: HashMap<String, OwnedVariant> = all.body().deserialize().unwrap();
    let pixmap = all[&t.props.icon_pixmap].try_clone().unwrap();
    let pixmaps: Vec<(i32, i32, Vec<u8>)> = pixmap.try_into().unwrap();
    assert_eq!(pixmaps, [(2, 1, vec![255, 255, 0, 0, 128, 0, 0, 255])]);
    let name = (interface, t.props.title.as_str());
    let title = ask(host, item, props, &t.std.get, &name).unwrap();
    let title: OwnedVariant = title.body().deserialize().unwrap();
    let said = matches!(&*title, Variant::Str(s) if s.as_str() == "KeyXtend");
    assert!(said, "{title:?}");
    let xml = ask(host, item, &t.std.introspectable, &t.std.introspect, &()).unwrap();
    let xml: String = xml.body().deserialize().unwrap();
    assert!(xml.contains("\"Activate\""), "{xml}");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_host_reads_the_item_and_a_click_opens_the_menu() {
    let t = table();
    let (_watcher, registered) = watcher();
    let (tell, clicks) = mpsc::channel();
    let on: OnTray = Box::new(move |e| {
        let _ = tell.send(e);
    });
    let icon = LinuxTray.show(&picture(255), "KeyXtend", on).unwrap();
    let (item, path) = registered.recv_timeout(ARRIVES).unwrap();
    assert_eq!(path, t.item.path);
    let host = zbus::block_on(Builder::session().build()).unwrap();
    read_item(&host, &item);
    let interface = t.item.interface.as_str();
    // A click whose place is not two numbers tells nothing; the next one does.
    ask(&host, &item, interface, "Activate", &("x", "y")).unwrap();
    ask(&host, &item, interface, "Activate", &(640_i32, 1050_i32)).unwrap();
    let click = clicks.recv_timeout(ARRIVES).unwrap();
    assert_eq!(click, TrayEvent::Click(Point { x: 640, y: 1050 }));
    let new_icon = MatchRule::builder()
        .msg_type(Type::Signal)
        .member(t.item.new_icon.clone())
        .build()
        .unwrap();
    let told = first_signal(&host, new_icon);
    icon.set(&picture(9), "KeyXtend").unwrap();
    let heard = told.recv_timeout(ARRIVES);
    assert!(heard.is_ok(), "hosts hear to read the picture again");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn the_item_leaves_with_its_icon_and_comes_back_to_a_new_watcher() {
    let t = table();
    let (first, registered) = watcher();
    let icon = LinuxTray
        .show(&picture(255), "KeyXtend", Box::new(|_| {}))
        .unwrap();
    let (item, _) = registered.recv_timeout(ARRIVES).unwrap();
    drop(first);
    let (_second, again) = watcher();
    assert_eq!(
        again.recv_timeout(ARRIVES).unwrap().0,
        item,
        "the same item, again"
    );
    let host = zbus::block_on(Builder::session().build()).unwrap();
    let gone = MatchRule::builder()
        .msg_type(Type::Signal)
        .member(t.bus.owner_changed.clone())
        .add_arg(item.clone())
        .build()
        .unwrap();
    let told = first_signal(&host, gone);
    drop(icon);
    let signal = told.recv_timeout(ARRIVES).unwrap();
    let (_, _, owner): (String, String, String) = signal.body().deserialize().unwrap();
    assert!(owner.is_empty(), "the item's connection closed");
}
