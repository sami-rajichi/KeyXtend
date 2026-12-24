//! The copy that is filmed for the book, over the whole app (the gate build alone): with the picture tool's made-up lists
//! its panels show exactly what `crates/kx-ui/qmltest/fixtures/bookviews.js` holds, by which the tool knows where to click
//! and what to mark. A new pose has the modules start again on other lists, letters come without a key, a notice stands on
//! the banner as `booknotes.js` beside them has it, and neither the clipboard nor a place is touched. Its pages of Snip and
//! of Dictation are in `snip` and `voice`.

mod refused;
mod snip;
mod voice;

use crate::rig::{Rig, WAIT, hear};
use keyxtend::boot::Boot;
use keyxtend::hidden::Run;
use keyxtend::{drain, posed};
use kx_module_api::ModuleState::Active;
use kx_module_api::ports::{
    BASE_DPI, Button, ChipsView, FaceAction, KeyId, Point, PointerEvent, SelChip,
};
use kx_module_api::{Clock, HostOs, ModuleId, ModuleStateChanged};
use kx_ui::{Hub, clip_acts, fill_acts};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use toml::Table;

/// The views, the made-up lists and the languages' words, each as its own test holds it.
const VIEWS: &str = include_str!("../../../../crates/kx-ui/qmltest/fixtures/bookviews.js");
const NOTES: &str = include_str!("../../../../crates/kx-ui/qmltest/fixtures/booknotes.js");
const MADE: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots-made.toml");
const WORDS: &str = include_str!("../../../../tools/kx-gates/kx-gates-shots.toml");
/// What stands before and after what a file of views or notices holds, and the language of the layout in front.
const STARTS: &str = " = ";
const ENDS: &str = ";";
const LANG: &str = "en";
/// The addresses that the copy is told to have known before.
const KNOWN: &str = "emails = [\"lina@example.com\"]";
/// The board's keys that open the panels.
const CLIP: &str = "clip";
const FILL: &str = "fill";

/// The copy that runs on the file of poses.
struct Film {
    hub: Arc<Hub>,
    file: PathBuf,
    number: u32,
    /// The hub has something new for the UI.
    woken: Receiver<()>,
    /// What the modules did since the last pose.
    moves: Receiver<ModuleStateChanged>,
}

/// What a panel shows, as the hub keeps it.
type Kept = fn(&Hub) -> String;

impl Film {
    /// Clicks key `id` on the board.
    fn tap(&self, id: &str) {
        let id = KeyId::new(id);
        let _ = self.hub.act(FaceAction::Tap { id, back: false });
    }

    /// Writes a pose with the lists `name` and what `more` says.
    fn pose(&mut self, name: &str, more: &str) {
        self.number += 1;
        while self.moves.try_recv().is_ok() {}
        fs::write(&self.file, text(self.number, name, more)).unwrap();
    }

    /// Waits until `module` runs again on the last pose.
    fn again(&self, module: ModuleId) {
        let mut all = std::iter::from_fn(|| self.moves.recv_timeout(WAIT).ok());
        assert!(
            all.any(|m| m.module == module && m.state == Active),
            "{module}"
        );
    }

    /// Waits until what `kept` reads holds `what`: its round, 0 where it has none.
    fn until(&self, kept: Kept, what: &str, holds: impl Fn(&Value) -> bool) -> i64 {
        loop {
            let now = serde_json::from_str(&kept(&self.hub)).unwrap_or(Value::Null);
            if holds(&now) {
                return now["round"].as_i64().unwrap_or(0);
            }
            let more = self.woken.recv_timeout(WAIT);
            assert!(more.is_ok(), "no {what}, but {}", told(&now));
        }
    }

    /// Waits until the panel that `kept` reads shows the book's view `name`: its round.
    fn shows(&self, kept: Kept, name: &str) -> i64 {
        let want = told(&book(VIEWS)[LANG][name]);
        self.until(kept, &format!("{name}\n{want}\n"), |now| told(now) == want)
    }

    /// Clicks Quick-fill's key, which does nothing before the hub hears that its module is ready.
    fn fill(&self) {
        self.until(Hub::words_json, "Quick-fill", |now| now["fill"] == true);
        self.tap(FILL);
    }
}

/// Tells `to` each time `hub` has something new for the UI; Quick-fill's panel, Dictation and Snip have a waker of their own.
fn wakes(hub: &Hub, to: &Sender<()>) {
    let [most, fill, voice, snip] = [(); 4].map(|()| to.clone());
    let wake = |tx: &Sender<()>| {
        let _ = tx.send(());
    };
    hub.set_waker(Box::new(move |_| wake(&most)));
    hub.set_fill_waker(Box::new(move || wake(&fill)));
    hub.set_voice_waker(Box::new(move |_| wake(&voice)));
    hub.set_snip_waker(Box::new(move |_| wake(&snip)));
}

/// The pose `number` with the lists `name`, as the picture tool writes one.
fn text(number: u32, name: &str, more: &str) -> String {
    let all: Table = MADE.parse().unwrap();
    let lists = all["made"][name][LANG].as_table().unwrap();
    format!("number = {number}\n{more}\n{lists}")
}

/// What the tool's table has typed in the first language, by its name.
fn letters(name: &str) -> String {
    let all: Table = WORDS.parse().unwrap();
    all["shots"]["lang"][0]["words"][name]
        .as_str()
        .unwrap()
        .to_owned()
}

/// What the tool has typed for the first login of its made-up lists.
fn login() -> String {
    let all: Table = MADE.parse().unwrap();
    let all = all["made"]["saved"][LANG]["logins"][0].as_array().unwrap();
    let texts: Vec<_> = all.iter().map(|t| t.as_str().unwrap()).collect();
    format!("typed = [\"fill\", \"{}\"]", texts.join("\", \""))
}

/// The book's views or notices in `file`, by language and name.
fn book(file: &str) -> Value {
    let (_, text) = file.split_once(STARTS).unwrap();
    serde_json::from_str(text.trim_end().trim_end_matches(ENDS)).unwrap()
}

/// What the tool goes by in a panel's `view`: its page and all that is written there, but not the numbers and pictures of
/// this one run.
fn told(view: &Value) -> Value {
    let mut view = view.clone();
    if let Some(all) = view.as_object_mut() {
        for run in ["round", "room", "opens"] {
            all.remove(run);
        }
    }
    bare(view.get_mut("rows"));
    bare(view.get_mut("sheet").and_then(|s| s.get_mut("rows")));
    view
}

/// Takes from `rows` what is of this one run.
fn bare(rows: Option<&mut Value>) {
    let rows = rows.and_then(Value::as_array_mut).into_iter().flatten();
    for row in rows.filter_map(Value::as_object_mut) {
        for run in ["id", "thumb"] {
            row.remove(run);
        }
    }
}

#[test]
fn the_panels_show_the_made_up_lists_as_the_book_has_them() {
    let rig = Rig::new();
    let poses = rig.exe.path().join("pose.toml");
    fs::write(rig.files().settings, voice::OFF).unwrap();
    fs::write(&poses, text(1, "many", KNOWN)).unwrap();
    let run = Run::Normal;
    let services = posed::posed(rig.services(&run), &poses);
    let mut boot = rig.load_with(&run, services, HostOs::Windows);
    let bus = boot.kernel.bus();
    let (_moves, moves) = hear::<ModuleStateChanged>(&bus);
    let (_strips, strips) = hear::<ChipsView>(&bus);
    let (wake, woken) = channel();
    wakes(&boot.hub, &wake);
    boot.start().unwrap();
    posed::follow(&mut boot).unwrap();
    let Boot {
        kernel,
        hub,
        requests,
        heard,
        ..
    } = boot;
    let thread = drain::spawn(kernel, Arc::clone(&hub), requests, None, None).unwrap();
    let mut film = Film {
        hub: Arc::clone(&hub),
        file: poses,
        number: 1,
        woken,
        moves,
    };
    views(&mut film, &rig, &strips);
    assert!(
        rig.writer.writes().is_empty(),
        "nothing went to the clipboard"
    );
    assert!(hub.quit());
    thread.join().unwrap();
    drop(heard);
    let asked = (rig.sealed.loads(), rig.sealed.saves());
    assert_eq!(asked, (0, 0), "no typed word is read, and none is added");
}

/// Goes through every view that the tool's scenes show.
fn views(film: &mut Film, rig: &Rig, strips: &Receiver<ChipsView>) {
    copies(film);
    fills(film);
    strip(film, rig, strips);
    notes(film);
    voice::pages(film);
    snip::pages(film);
}

/// Goes through the views of the clipboard history as the tool's scenes do.
fn copies(film: &mut Film) {
    let act = |film: &Film, kind: &str, arg: i32, round| film.hub.clip_act(kind, arg, round);
    let shows = |film: &Film, name: &str| film.shows(Hub::clip_json, name);
    film.tap(CLIP);
    let round = shows(film, "copies-many");
    act(film, clip_acts::DELETE_ALL, 0, round);
    let round = shows(film, "copies-ask");
    act(film, clip_acts::NO, 0, round);
    let round = shows(film, "copies-many");
    act(film, clip_acts::TICK, 1, round);
    let round = shows(film, "copies-panel");
    act(film, clip_acts::CLOSE, 0, round);
    film.tap(CLIP);
    shows(film, "copies-many");
    film.pose(
        "many",
        &format!("typed = [\"clip\", \"{}\"]", letters("find")),
    );
    let round = shows(film, "copies-find");
    act(film, clip_acts::CLOSE, 0, round);
    let lists = [
        ("four", "copies-tick", &[3_usize][..]),
        ("five", "copies-rows", &[2, 3, 4]),
    ];
    for (list, name, rows) in lists {
        film.pose(list, "");
        film.again(kx_mod_clipboard::ID);
        film.tap(CLIP);
        for (done, row) in rows.iter().enumerate() {
            let laid = |v: &Value| v["ticked"] == done && v["rows"][*row].is_object();
            let round = film.until(Hub::clip_json, name, laid);
            act(film, clip_acts::TICK, i32::try_from(*row).unwrap(), round);
        }
        let round = shows(film, name);
        act(film, clip_acts::CLOSE, 0, round);
    }
}

/// Goes through Quick-fill's views as the tool's scenes do.
fn fills(film: &mut Film) {
    let row = |film: &Film, n: i32, round| film.hub.fill_act(fill_acts::ROW, "open", n, round);
    let press = |film: &Film, id: &str, round| film.hub.fill_act(fill_acts::BUTTON, id, 0, round);
    let shows = |film: &Film, name: &str| film.shows(Hub::fill_json, name);
    film.pose("saved", "");
    film.again(kx_mod_vault::ID);
    film.fill();
    let round = shows(film, "fill-list");
    row(film, 0, round);
    let round = shows(film, "fill-entry");
    press(film, "close", round);
    film.fill();
    let round = shows(film, "fill-list");
    press(film, "new", round);
    let round = shows(film, "fill-kinds");
    film.hub.fill_act(fill_acts::KIND, "login", 0, round);
    let picked = |now: &Value| now["sheet"]["name"].is_object() && now["sheet"]["kind"] == "login";
    film.until(Hub::fill_json, "the form", picked);
    film.pose("saved", &login());
    let round = shows(film, "fill-form");
    press(film, "close", round);
    film.fill();
    let round = shows(film, "fill-list");
    press(film, "backup", round);
    let round = shows(film, "fill-places");
    row(film, 1, round);
    // Letters that came before their line would be lost.
    let asks = |now: &Value| now["sheet"]["is"] == "password";
    film.until(Hub::fill_json, "password", asks);
    let typed = format!("typed = [\"fill\", \"{}\"]", letters("boats"));
    film.pose("saved", &typed);
    let round = shows(film, "fill-password");
    press(film, "close", round);
    film.pose("saved", "backed = true");
    film.again(kx_mod_vault::ID);
    film.fill();
    let round = shows(film, "fill-list");
    press(film, "backup", round);
    let round = shows(film, "fill-backup");
    press(film, "close", round);
}

/// The strip of small keys comes by the words that a pose marks. By its caret it comes only once a click fell there, as in
/// every other program: Paste alone.
fn strip(film: &mut Film, rig: &Rig, strips: &Receiver<ChipsView>) {
    let shown = || loop {
        let all = keys(&strips.recv_timeout(WAIT).unwrap());
        if !all.is_empty() {
            return all;
        }
    };
    let screen = format!("screen = [0, 0, 1920, 1032, {BASE_DPI}]");
    film.pose("saved", &format!("marked = [100, 40, 90, 20]\n{screen}"));
    assert_eq!(shown().len(), 4);
    film.pose("saved", &format!("caret = [190, 40, 2, 20]\n{screen}"));
    let gone = |view| view == ChipsView::Hidden;
    let mut views = std::iter::from_fn(|| strips.recv_timeout(WAIT).ok());
    assert!(views.any(gone), "nobody clicked there");
    let (button, at, ours) = (Button::Left, Point { x: 190, y: 50 }, false);
    let dpi = BASE_DPI;
    for event in [
        PointerEvent::Down {
            button,
            at,
            ours,
            dpi,
        },
        PointerEvent::Up { button, at, ours },
    ] {
        let dropped = rig.pointer.feed(event, rig.clock().now());
        assert!(!dropped, "the click goes to that program");
    }
    assert_eq!(shown(), [SelChip::Paste]);
}

/// The small keys that `view` shows.
fn keys(view: &ChipsView) -> Vec<SelChip> {
    match view {
        ChipsView::Shown { chips, .. } => chips.clone(),
        ChipsView::Hidden => Vec::new(),
    }
}

/// Has the banner show each of the app's own notices that a scene tells of.
fn notes(film: &mut Film) {
    let taken: Kept = |hub| serde_json::to_string(&hub.take_notices()).unwrap();
    for (name, want) in book(NOTES)[LANG].as_object().unwrap() {
        film.pose("saved", &format!("note = \"{name}\""));
        let same = |n: &Value| ["text", "ask", "retry"].iter().all(|k| n[k] == want[k]);
        let shown = |now: &Value| now.as_array().is_some_and(|all| all.iter().any(same));
        film.until(taken, name, shown);
    }
}
