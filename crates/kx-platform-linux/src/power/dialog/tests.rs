use super::*;
use crate::testbus::{Fake, serve};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;
use zbus::Message;
use zbus::message::Flags;

/// The longest wait for a call to reach the stand-in.
const SOON: Duration = Duration::from_secs(5);

/// What a call says: its path, interface and member, and whether it wants an answer.
type Said = (String, String, String, bool);

fn said(call: &Message) -> Said {
    let h = call.header();
    let text = |v: Option<String>| v.unwrap_or_default();
    let quiet = h.primary().flags().contains(Flags::NO_REPLY_EXPECTED);
    (
        text(h.path().map(ToString::to_string)),
        text(h.interface().map(ToString::to_string)),
        text(h.member().map(ToString::to_string)),
        !quiet,
    )
}

/// A stand-in for `desktop`'s dialog that tells what it is asked and never answers. It holds the real name, so no test
/// can reach a real dialog.
fn stand_in(desktop: Desktop) -> (Fake, Receiver<Said>) {
    let (tx, asked) = mpsc::channel();
    let name = &TABLE.as_ref().unwrap().ask(desktop).unwrap().bus;
    let fake = serve(name, move |_, call| {
        let _ = tx.send(said(call));
    });
    (fake, asked)
}

#[test]
fn a_desktop_we_do_not_know_has_no_dialog_and_joins_no_bus() {
    let power = LinuxPower::new(Desktop::Other);
    assert_eq!(power.open(), Err(PowerError::Unavailable));
}

#[test]
fn only_a_name_no_program_has_reads_as_no_dialog() {
    let gone = fdo::Error::ServiceUnknown(String::new());
    assert_eq!(refusal(&gone), PowerError::Unavailable);
    let late = fdo::Error::TimedOut(String::new());
    assert_eq!(refusal(&late), PowerError::Failed);
}

#[test]
#[ignore = "needs a private session bus (dbus-run-session)"]
fn each_desktop_is_asked_once_for_its_dialog_and_never_waited_for() {
    for desktop in [Desktop::Gnome, Desktop::Kde] {
        let (_fake, asked) = stand_in(desktop);
        assert_eq!(LinuxPower::new(desktop).open(), Ok(()));
        let ask = TABLE.as_ref().unwrap().ask(desktop).unwrap();
        let want = (
            ask.path.clone(),
            ask.interface.clone(),
            ask.method.clone(),
            false,
        );
        assert_eq!(asked.recv_timeout(SOON), Ok(want));
        assert!(asked.try_recv().is_err(), "{desktop:?} was asked twice");
    }
}

#[test]
#[ignore = "needs a private session bus (dbus-run-session)"]
fn a_desktop_whose_dialog_is_missing_has_none() {
    let t = TABLE.as_ref().unwrap();
    let text = |s: &str| s.to_owned();
    let nobody = Ask {
        bus: text("org.keyxtend.test.Nobody"),
        path: text("/"),
        interface: text("org.keyxtend.test.Nobody"),
        method: text("Nothing"),
    };
    let bus = Bus::default().get(t.wait()).unwrap();
    let missing = zbus::block_on(ready(&bus, &nobody)).unwrap_err();
    assert_eq!(refusal(&missing), PowerError::Unavailable);
}
