//! The watch over a stand-in app on a private bus, which stands for the session's bus and the accessibility bus both.

use super::*;
use crate::a11y::terminal;
use crate::testbus::{Fake, member, reply, serve};
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldChange, FieldKind};
use std::collections::HashMap;
use std::sync::{Mutex, mpsc};
use zbus::{Connection, Message, Variant};

/// A wait long enough for any test machine.
const LONG: Duration = Duration::from_secs(10);
/// How long to listen before asking again for what may have come too early.
const SHORT: Duration = Duration::from_millis(20);
/// The names the stand-in takes: the launcher of the accessibility bus, and its registry.
const LAUNCHER: &str = "org.a11y.Bus";
const REGISTRY: &str = "org.a11y.atspi.Registry";
/// The process the watch takes itself for, which the stand-in, in this very process, is not.
const OTHER: u32 = 0;
/// Roles and states as AT-SPI numbers them.
const ENTRY: u32 = 79;
const PASSWORD: u32 = 40;
const TERMINAL: u32 = 60;
const EDITABLE: u32 = 1 << 7;
const FOCUSED: u32 = 1 << 12;
/// An app's element.
const BOX: &str = "/org/a11y/atspi/accessible/7";

/// The stand-in app's one box.
#[derive(Clone)]
struct Held {
    role: u32,
    text: String,
    caret: i32,
    selected: Option<(i32, i32)>,
    editable: bool,
    focused: bool,
}

/// The stand-in: its connection, its box, and how often its text was read.
struct App {
    bus: Fake,
    held: Arc<Mutex<Held>>,
    reads: Arc<Mutex<usize>>,
}

impl App {
    /// An app whose box holds `text` with the caret at its end.
    fn new(role: u32, text: &str) -> Self {
        let caret = i32::try_from(text.chars().count()).unwrap();
        let held = Held {
            role,
            text: text.to_owned(),
            caret,
            selected: None,
            editable: true,
            focused: true,
        };
        let held = Arc::new(Mutex::new(held));
        let reads = Arc::new(Mutex::new(0));
        let (its, count) = (Arc::clone(&held), Arc::clone(&reads));
        let bus = serve(LAUNCHER, move |conn, call| {
            let held = lock(&its).clone();
            answer(conn, call, &held, &count);
        });
        zbus::block_on(bus.0.request_name(REGISTRY)).unwrap();
        Self { bus, held, reads }
    }

    /// Says that its box took the focus, as GTK says it.
    fn focuses(&self) {
        let none: HashMap<String, Variant<'_>> = HashMap::new();
        let body = ("focused", 1, 0, Variant::from(0), none);
        self.emit("org.a11y.atspi.Event.Object", "StateChanged", &body);
    }

    /// Says that its box may be written from now on, or no more.
    fn turns(&self, editable: bool) {
        lock(&self.held).editable = editable;
        let none: HashMap<String, Variant<'_>> = HashMap::new();
        let body = ("editable", i32::from(editable), 0, Variant::from(0), none);
        self.emit("org.a11y.atspi.Event.Object", "StateChanged", &body);
    }

    /// Says that its caret moved, as GTK says it.
    fn moves(&self) {
        let none: HashMap<String, Variant<'_>> = HashMap::new();
        let body = ("", lock(&self.held).caret, 0, Variant::from(0), none);
        self.emit("org.a11y.atspi.Event.Object", "TextCaretMoved", &body);
    }

    /// Says that its window was left.
    fn leaves(&self) {
        let none: HashMap<String, Variant<'_>> = HashMap::new();
        let body = ("", 0, 0, Variant::from(0), none);
        self.emit("org.a11y.atspi.Event.Window", "Deactivate", &body);
    }

    fn emit<B: serde::Serialize + zbus::DynamicType>(&self, of: &str, member: &str, body: &B) {
        let sent = self.bus.0.emit_signal(None::<&str>, BOX, of, member, body);
        zbus::block_on(sent).unwrap();
    }
}

/// Answers one call as the launcher, the registry and the box.
fn answer(conn: &Connection, call: &Message, held: &Held, reads: &Mutex<usize>) {
    match member(call).as_str() {
        "GetAddress" => {
            let here = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap();
            reply(conn, call, &(here,));
        }
        "GetRole" => reply(conn, call, &(held.role,)),
        "GetState" => {
            let on = |is: bool, bit: u32| if is { bit } else { 0 };
            let states = on(held.editable, EDITABLE) | on(held.focused, FOCUSED);
            reply(conn, call, &(vec![states, 0],));
        }
        "Get" => reply(conn, call, &(Variant::from(held.caret),)),
        "GetNSelections" => reply(conn, call, &(i32::from(held.selected.is_some()),)),
        "GetSelection" => reply(conn, call, &held.selected.unwrap_or((-1, -1))),
        "GetText" => {
            *lock(reads) += 1;
            let body = call.body();
            let (from, to): (i32, i32) = body.deserialize().unwrap();
            let [from, to] = [from, to].map(|n| usize::try_from(n).unwrap());
            let text: String = held.text.chars().skip(from).take(to - from).collect();
            reply(conn, call, &(text,));
        }
        _ => reply(conn, call, &()),
    }
}

/// A watch that takes itself for process `me`, and what it tells.
fn watch(me: u32) -> (Box<dyn FieldRun>, Receiver<FieldChange>) {
    let (mut run, told) = started(me, 5000);
    // A look is answered only once the watch hears the bus.
    run.look().unwrap();
    (run, told)
}

/// A watch just started, whose reads wait `read_ms` at most, and what it tells.
fn started(me: u32, read_ms: u32) -> (Box<dyn FieldRun>, Receiver<FieldChange>) {
    let (tell, told) = mpsc::channel();
    let cfg = FieldConfig {
        read_ms,
        read_chars: 17,
    };
    let tell = Box::new(move |change| {
        let _ = tell.send(change);
    });
    let work = move |inbox: &Receiver<Job>, shared: &Arc<Shared>, cfg| work(me, inbox, shared, cfg);
    (spawn(cfg, tell, work).unwrap(), told)
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn the_words_before_the_caret_are_read_and_checked() {
    let app = App::new(ENTRY, "some words nobody needs, then hello wide wor");
    let (mut run, told) = watch(OTHER);
    app.focuses();
    let change = told.recv_timeout(LONG).unwrap();
    assert!(change.kind == FieldKind::Text && change.box_id != 0);
    let words = run.before_cursor(2).unwrap().text.unwrap();
    assert_eq!(words.expose(), "wide wor");
    let all = run.before_cursor(9).unwrap().text.unwrap();
    assert_eq!(
        all.expose(),
        "hello wide wor",
        "the word the cap cut is gone"
    );
    let ends = |run: &mut dyn FieldRun, text: &str| run.ends_with(&Redacted::new(text.to_owned()));
    assert_eq!(ends(&mut *run, "wor").ends, Some(true));
    assert_eq!(ends(&mut *run, "word").ends, Some(false));
    lock(&app.held).selected = Some((36, 30));
    let held = ends(&mut *run, "hello ");
    assert!(held.selected && held.ends == Some(false));
    let before = run.before_cursor(1).unwrap().text.unwrap();
    assert_eq!(before.expose(), "then ", "what stands before the selection");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_password_box_and_one_that_shows_marks_are_never_read() {
    let app = App::new(PASSWORD, "secret words");
    let (mut run, told) = watch(OTHER);
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Password);
    assert_eq!(run.before_cursor(3).unwrap().text, None);
    assert_eq!(*lock(&app.reads), 0, "its text was never asked for");
    let hold = |text: &str, caret| {
        *lock(&app.held) = Held {
            role: ENTRY,
            text: text.to_owned(),
            caret,
            selected: None,
            editable: true,
            focused: true,
        };
    };
    hold("••••••", 6);
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Password);
    // An empty box looks like any other until its first letter shows as a mark.
    hold("", 0);
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Text);
    hold("•", 1);
    let read = run.before_cursor(3).unwrap();
    assert_eq!((read.kind, read.text), (FieldKind::Password, None));
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_window_that_was_left_leaves_no_box_and_our_own_keeps_the_last() {
    let app = App::new(ENTRY, "hello");
    let (mut run, told) = watch(OTHER);
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Text);
    app.leaves();
    let left = told.recv_timeout(LONG).unwrap();
    assert_eq!((left.kind, left.box_id), (FieldKind::Unknown, 0));
    assert_eq!(run.before_cursor(1).unwrap().text, None);
    let (mut mine, quiet) = watch(process::id());
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Text);
    let until = Instant::now() + LONG;
    while mine.look() != Ok(None) {
        assert!(Instant::now() < until, "our own box was never heard");
    }
    assert!(quiet.try_recv().is_err(), "nothing told of our own");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_moved_caret_is_told_for_the_box_with_the_focus_alone_and_reads_nothing() {
    let app = App::new(ENTRY, "hello wide world");
    let (mut run, told) = watch(OTHER);
    let (tell, moved) = mpsc::channel();
    run.hear_caret(Box::new(move || {
        let _ = tell.send(());
    }));
    lock(&app.held).focused = false;
    app.moves();
    app.focuses();
    // Told in order, so the move was heard by now.
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::None);
    lock(&app.held).focused = true;
    app.focuses();
    told.recv_timeout(LONG).unwrap();
    assert!(moved.try_recv().is_err(), "before any box had the focus");
    let reads = *lock(&app.reads);
    app.moves();
    moved.recv_timeout(LONG).unwrap();
    assert!(told.try_recv().is_err(), "the box is the same");
    assert_eq!(*lock(&app.reads), reads, "its text was not asked for");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_box_that_turns_writable_while_it_holds_the_focus_is_told_again() {
    let app = App::new(ENTRY, "hello wide world");
    lock(&app.held).editable = false;
    let (mut run, told) = watch(OTHER);
    app.focuses();
    let loading = told.recv_timeout(LONG).unwrap();
    assert_eq!(loading.kind, FieldKind::Unknown);
    app.turns(true);
    let loaded = told.recv_timeout(LONG).unwrap();
    assert_eq!(loaded.kind, FieldKind::Text);
    assert_eq!(loaded.box_id, loading.box_id, "the same box");
    let words = run.before_cursor(1).unwrap().text.unwrap();
    assert_eq!(words.expose(), "world");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_window_left_and_at_once_focused_again_keeps_its_box() {
    let app = App::new(ENTRY, "hello");
    let (_run, told) = watch(OTHER);
    let kind = || told.recv_timeout(LONG).unwrap().kind;
    app.focuses();
    assert_eq!(kind(), FieldKind::Text);
    // Many rounds, as two events out of order would only now and then come so.
    for round in 0..50 {
        app.leaves();
        app.focuses();
        assert_eq!(kind(), FieldKind::Unknown, "round {round}");
        assert_eq!(kind(), FieldKind::Text, "round {round}");
    }
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_box_in_front_before_the_watch_is_known_by_its_first_moved_caret() {
    let app = App::new(ENTRY, "hello wide world");
    let (mut run, told) = watch(OTHER);
    assert_eq!(run.before_cursor(1).unwrap().text, None, "not heard yet");
    app.moves();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Text);
    let words = run.before_cursor(1).unwrap().text.unwrap();
    assert_eq!(words.expose(), "world");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_terminal_is_known_until_it_is_left_or_the_watch_ends() {
    let app = App::new(TERMINAL, "alex@pc:~$ ");
    let (run, told) = watch(OTHER);
    assert!(!terminal());
    app.focuses();
    assert_eq!(told.recv_timeout(LONG).unwrap().kind, FieldKind::Unknown);
    assert!(terminal());
    app.leaves();
    told.recv_timeout(LONG).unwrap();
    assert!(!terminal());
    app.focuses();
    told.recv_timeout(LONG).unwrap();
    assert!(terminal());
    drop(run);
    let until = Instant::now() + LONG;
    while terminal() {
        assert!(Instant::now() < until, "an ended watch still speaks");
    }
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_registry_slower_than_a_read_still_tells_the_focus() {
    let app = App::new(ENTRY, "hello");
    // No call is as fast as that, so only the registry's own wait lets the watch start, and no box says what it is.
    let (mut run, told) = started(OTHER, 0);
    let until = Instant::now() + LONG;
    let seen = loop {
        assert!(Instant::now() < until, "no focus was told");
        app.focuses();
        if let Ok(change) = told.recv_timeout(SHORT) {
            break change;
        }
    };
    assert_eq!(seen, FieldChange::UNSEEN);
    assert_eq!(run.look(), Err(FieldError::TimedOut), "the watch lives");
}

/// The element at `path` of the app named `app`.
fn node(app: &str, path: &str) -> Node {
    let [app, path] = [app, path].map(str::to_owned);
    Node { app, path }
}

#[test]
fn a_caret_in_another_app_is_followed_only_into_a_box_back_in_the_focus() {
    let last = Last::default();
    let (shell, text) = (node(":1.7", "/stage"), node(":1.5", "/a"));
    assert!(follow(&last, Heard::Caret(text.clone()), false).is_none());
    follow(&last, Heard::Focus(shell.clone()), false);
    assert!(follow(&last, Heard::Caret(text.clone()), false).is_none());
    assert_eq!(
        *lock(&last),
        Some(shell),
        "a caret out of focus is no one's"
    );
    let told = follow(&last, Heard::Caret(text.clone()), true);
    assert!(matches!(told, Some(Tells::Box)), "GNOME's menu closed");
    assert_eq!(*lock(&last), Some(text));
}
