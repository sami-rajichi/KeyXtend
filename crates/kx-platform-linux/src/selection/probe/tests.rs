//! The watch over a stand-in app on a private bus, which stands for the session's bus and the accessibility bus both,
//! and the rule that keeps the element a look asks.

use super::*;
use crate::testbus::{Fake, member, reply, serve};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use zbus::{Connection, Message, Variant};

/// A wait long enough for any test machine.
const LONG: Duration = Duration::from_secs(10);
/// The names the stand-in takes: the launcher of the accessibility bus, and its registry.
const LAUNCHER: &str = "org.a11y.Bus";
const REGISTRY: &str = "org.a11y.atspi.Registry";
/// The process the watch takes itself for, which the stand-in, in this very process, is not.
const OTHER: u32 = 0;
/// Roles, states and coordinates as AT-SPI numbers them.
const ENTRY: u32 = 79;
const PASSWORD: u32 = 40;
const EDITABLE: u32 = 1 << 7;
const FOCUSED: u32 = 1 << 12;
const SCREEN: u32 = 0;
/// An app's element.
const BOX: &str = "/org/a11y/atspi/accessible/7";
/// Where the stand-in's window sits on the screen, and its characters' size.
const WINDOW_AT: (i32, i32) = (400, 300);
const CHAR: (i32, i32) = (10, 20);

/// The stand-in app's one box; `placed` when it knows where its window is, as an X11 app does.
#[derive(Clone)]
struct Held {
    role: u32,
    text: String,
    caret: i32,
    selected: Option<(i32, i32)>,
    placed: bool,
}

/// The stand-in: its connection, its box, and how often its text was read.
struct App {
    bus: Fake,
    held: Arc<Mutex<Held>>,
    reads: Arc<Mutex<usize>>,
}

impl App {
    /// An app whose box of `role` holds `text`, with the caret at its start.
    fn new(role: u32, text: &str, placed: bool) -> Self {
        let held = Held {
            role,
            text: text.to_owned(),
            caret: 0,
            selected: None,
            placed,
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
        self.emit("StateChanged", "focused", 1);
    }

    /// Selects from `from` to `to` and says so.
    fn selects(&self, from: i32, to: i32) {
        lock(&self.held).selected = Some((from, to));
        self.emit("TextSelectionChanged", "", 0);
    }

    fn emit(&self, member: &str, detail: &str, on: i32) {
        let none: HashMap<String, Variant<'_>> = HashMap::new();
        let body = (detail, on, 0, Variant::from(0), none);
        let of = "org.a11y.atspi.Event.Object";
        let sent = self.bus.0.emit_signal(None::<&str>, BOX, of, member, &body);
        zbus::block_on(sent).unwrap();
    }
}

/// Character `at`'s box, counted from the screen or from the window, which are one for an app that is not `placed`.
fn char_box(held: &Held, at: i32, coords: u32) -> (i32, i32, i32, i32) {
    let (dx, dy) = if coords == SCREEN && held.placed {
        WINDOW_AT
    } else {
        (0, 0)
    };
    (dx + CHAR.0 * at, dy + CHAR.1, CHAR.0, CHAR.1)
}

/// Answers one call as the launcher, the registry and the box.
fn answer(conn: &Connection, call: &Message, held: &Held, reads: &Mutex<usize>) {
    let body = call.body();
    match member(call).as_str() {
        "GetAddress" => {
            let here = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap();
            reply(conn, call, &(here,));
        }
        "GetRole" => reply(conn, call, &(held.role,)),
        "GetState" => reply(conn, call, &(vec![EDITABLE | FOCUSED, 0],)),
        "Get" => reply(conn, call, &(Variant::from(held.caret),)),
        "GetNSelections" => reply(conn, call, &(i32::from(held.selected.is_some()),)),
        "GetSelection" => reply(conn, call, &held.selected.unwrap_or((-1, -1))),
        "GetText" => {
            *lock(reads) += 1;
            let (from, to): (i32, i32) = body.deserialize().unwrap();
            let [from, to] = [from, to].map(|n| usize::try_from(n).unwrap());
            let text: String = held.text.chars().skip(from).take(to - from).collect();
            reply(conn, call, &(text,));
        }
        "GetRangeExtents" => {
            let (from, to, coords): (i32, i32, u32) = body.deserialize().unwrap();
            let (x, y, _, h) = char_box(held, from, coords);
            reply(conn, call, &(x, y, CHAR.0 * (to - from), h));
        }
        "GetCharacterExtents" => {
            let (at, coords): (i32, u32) = body.deserialize().unwrap();
            reply(conn, call, &char_box(held, at, coords));
        }
        _ => reply(conn, call, &()),
    }
}

/// A watch on a session that is Wayland or not, which takes itself for another process, and what it tells.
fn watch(wayland: bool) -> (Box<dyn SelRun>, Receiver<()>) {
    let (tell, told) = mpsc::channel();
    let cfg = SelConfig {
        settle_ms: 1,
        read_ms: 5000,
        looks_per_s: 100,
    };
    let tell = Box::new(move || {
        let _ = tell.send(());
    });
    let work = move |inbox, shared: &Arc<Shared>, cfg| work(OTHER, wayland, inbox, shared, cfg);
    let mut run = spawn(cfg, tell, work).unwrap();
    // A look is answered only once the watch hears the bus.
    run.look().unwrap();
    (run, told)
}

/// The box of `chars` characters from `at` on the stand-in's one line, on the screen.
fn on_screen(at: i32, chars: i32) -> Rect {
    let (x, y) = (WINDOW_AT.0 + CHAR.0 * at, WINDOW_AT.1 + CHAR.1);
    Rect {
        x,
        y,
        w: CHAR.0 * chars,
        h: CHAR.1,
    }
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_selection_shows_its_line_and_reads_up_to_its_cap() {
    let app = App::new(ENTRY, "hello wide world", true);
    let (mut run, told) = watch(false);
    app.focuses();
    told.recv_timeout(LONG).unwrap();
    app.selects(6, 16);
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert!(spot.kind == SelKind::Editable && spot.selected && spot.box_id != 0);
    assert!(!spot.unplaced);
    assert_eq!(
        (spot.first, spot.last),
        (Some(on_screen(6, 10)), Some(on_screen(6, 10)))
    );
    assert!(run.still(spot.box_id));
    assert_eq!(run.read(spot.box_id, 4).unwrap().expose(), "wide");
    assert_eq!(run.read(spot.box_id, 40).unwrap().expose(), "wide world");
    assert!(!run.still(spot.box_id.wrapping_add(1)), "another box");
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn on_wayland_an_app_that_knows_no_screen_place_shows_no_boxes() {
    let app = App::new(ENTRY, "hello wide world", false);
    let (mut run, told) = watch(true);
    app.focuses();
    app.selects(6, 10);
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert!(
        spot.selected && spot.unplaced,
        "the selection still counts, by the keyboard"
    );
    assert_eq!((spot.first, spot.last), (None, None));
    lock(&app.held).placed = true;
    let spot = run.look().unwrap();
    assert_eq!(spot.first, Some(on_screen(6, 4)), "an X11 app on Wayland");
    assert!(!spot.unplaced);
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_bare_caret_shows_its_box() {
    let app = App::new(ENTRY, "hello", true);
    let (mut run, told) = watch(false);
    lock(&app.held).caret = 3;
    app.focuses();
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert!(!spot.selected && spot.first.is_none());
    assert_eq!(spot.caret, Some(on_screen(3, 1)));
    assert_eq!(spot.offset, None, "its box tells it apart");
    assert_eq!(
        run.read(spot.box_id, 4).unwrap().expose(),
        "",
        "nothing selected"
    );
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_caret_with_no_screen_place_tells_its_place_in_the_text() {
    let app = App::new(ENTRY, "hello", false);
    let (mut run, told) = watch(true);
    lock(&app.held).caret = 3;
    app.focuses();
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert_eq!((spot.caret, spot.offset), (None, Some(3)));
    app.selects(1, 4);
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert!(
        spot.selected && spot.offset.is_none(),
        "a selection is no caret"
    );
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_password_box_is_closed_and_never_read() {
    let app = App::new(PASSWORD, "secret words", true);
    let (mut run, told) = watch(false);
    app.focuses();
    app.selects(0, 6);
    told.recv_timeout(LONG).unwrap();
    let spot = run.look().unwrap();
    assert_eq!((spot.kind, spot.selected), (SelKind::Closed, false));
    assert_eq!(run.read(spot.box_id, 6).unwrap_err(), SelError::Closed);
    assert_eq!(*lock(&app.reads), 0, "its text was never asked for");
}

fn node(app: &str, path: &str) -> Node {
    Node {
        app: app.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
fn a_selection_in_another_app_counts_only_before_any_focus() {
    let last = Last::default();
    assert!(
        follow(&last, Heard::Selected(node(":1.5", "/a")), false),
        "before any focus"
    );
    assert!(follow(&last, Heard::Focus(node(":1.7", "/b")), false));
    assert!(!follow(&last, Heard::Selected(node(":1.5", "/a")), false));
    assert!(
        follow(&last, Heard::Selected(node(":1.7", "/c")), false),
        "a part of the page"
    );
    assert_eq!(*lock(&last), Some(node(":1.7", "/c")));
}

#[test]
fn a_caret_heard_before_any_focus_is_followed_as_kde_apps_send_no_selection_event() {
    let last = Last::default();
    assert!(follow(&last, Heard::Caret(node(":1.5", "/a")), false));
    assert_eq!(*lock(&last), Some(node(":1.5", "/a")));
    assert!(
        !follow(&last, Heard::Caret(node(":1.9", "/z")), false),
        "another app's caret"
    );
}

#[test]
fn a_window_left_a_caret_or_a_turn_counts_only_in_the_app_heard_last() {
    let last = Last::default();
    follow(&last, Heard::Focus(node(":1.7", "/b")), false);
    assert!(!follow(&last, Heard::Caret(node(":1.5", "/a")), false));
    assert!(follow(&last, Heard::Caret(node(":1.7", "/c")), false));
    assert_eq!(
        *lock(&last),
        Some(node(":1.7", "/b")),
        "a caret keeps the element"
    );
    assert!(!follow(&last, Heard::Turned(node(":1.7", "/x")), false));
    assert!(follow(&last, Heard::Turned(node(":1.7", "/b")), false));
    assert!(!follow(&last, Heard::Left(":1.5".to_owned()), false));
    assert!(follow(&last, Heard::Left(":1.7".to_owned()), false));
    assert_eq!(*lock(&last), None);
}

#[test]
fn a_change_in_another_app_s_focused_box_is_followed_as_gnome_s_shell_may_hold_the_focus() {
    let last = Last::default();
    follow(&last, Heard::Focus(node(":1.7", "/stage")), false);
    assert!(follow(&last, Heard::Selected(node(":1.5", "/a")), true));
    assert_eq!(*lock(&last), Some(node(":1.5", "/a")));
    follow(&last, Heard::Focus(node(":1.7", "/stage")), false);
    assert!(
        follow(&last, Heard::Caret(node(":1.5", "/a")), true),
        "a KDE app"
    );
    assert_eq!(*lock(&last), Some(node(":1.5", "/a")));
}

#[test]
fn only_another_app_s_selection_or_caret_asks_whether_its_box_holds_the_focus() {
    let last = Last::default();
    let first = Heard::Selected(node(":1.5", "/a"));
    assert!(retaken(&last, &first, |_| true), "in front before the ears");
    let asked = Mutex::new(0);
    let focused = |_: &Node| {
        *lock(&asked) += 1;
        true
    };
    follow(&last, Heard::Focus(node(":1.7", "/b")), false);
    assert!(
        !retaken(&last, &Heard::Caret(node(":1.7", "/c")), focused),
        "the same app"
    );
    assert!(!retaken(&last, &Heard::Focus(node(":1.5", "/a")), focused));
    assert_eq!(*lock(&asked), 0);
    assert!(retaken(
        &last,
        &Heard::Selected(node(":1.5", "/a")),
        focused
    ));
    assert!(!retaken(&last, &Heard::Caret(node(":1.5", "/a")), |_| {
        false
    }));
    assert_eq!(*lock(&asked), 1);
}
