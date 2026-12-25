//! Apps that need real key presses (edge 11): each listed app by its id, with its window's icon while open, else the
//! theme's; Remove writes the list without it. Add lists the apps open now; a click ticks, Add (n) dims with no ticks
//! and adds the ticked, and a pick the owner's check refuses is left out with a note saying why.

use super::{Rule, SetRig, en, id, one, quiet, real, sane};
use kx_module_api::ports::{Pixels, Rect, Screen};
use kx_module_api::{ModuleId, Redacted};
use kx_platform::ui::OpenApp;
use kx_ui::Request;
use kx_ui::settings_acts as acts;
use serde_json::{Value as Json, json};
use toml::{Table, Value};

/// The keyboard owner and its list of apps.
pub(super) const OWNER: &str = "keyboard";
pub(super) const KEY: &str = "key_apps";
/// What an open app's icon URL starts with.
const ICON_URL: &str = "image://apps/";
/// What every app id the tests' capped check takes ends with.
const EXE: &str = ".exe";

/// An open app `id`, its window titled after it, with an icon when `icon`.
pub(super) fn app(id: &str, icon: bool) -> OpenApp {
    let pixels = || Pixels::new(1, 1, vec![0; 4], 1).unwrap();
    OpenApp {
        id: id.into(),
        title: Redacted::new(format!("{id} window")),
        icon: icon.then(pixels),
    }
}

/// `ids` as the list's value.
pub(super) fn list(ids: &[&str]) -> Value {
    Value::Array(ids.iter().map(|i| Value::from(*i)).collect())
}

/// The window on the apps list, the keyboard listing `listed` and `open` open now.
pub(super) fn apps(listed: &[&str], open: Vec<OpenApp>) -> SetRig {
    on(SetRig::new(), listed, open)
}

/// `rig` on the apps list, the keyboard listing `listed` and `open` open now.
fn on(rig: SetRig, listed: &[&str], open: Vec<OpenApp>) -> SetRig {
    rig.apps().set(open);
    rig.desk.set(id(OWNER), KEY, list(listed));
    rig.go(OWNER);
    assert!(rig.act(acts::OPEN, OWNER, KEY, 0));
    rig
}

/// The Apps view once the open apps came, read until then.
pub(super) fn found(rig: &SetRig) -> Json {
    loop {
        let v = rig.view()["apps"].clone();
        if v["loading"] == false {
            return v;
        }
        rig.wait();
    }
}

/// The rows' `field`, in order.
pub(super) fn each(v: &Json, field: &str) -> Vec<Json> {
    let rows = v["rows"].as_array().unwrap();
    rows.iter().map(|r| r[field].clone()).collect()
}

/// The footer's actions now.
fn foot(rig: &SetRig) -> Json {
    rig.view()["acts"].clone()
}

/// A screen at `dpi`.
pub(super) fn screen(dpi: u32) -> Screen {
    let rect = Rect {
        x: 0,
        y: 0,
        w: 800,
        h: 600,
    };
    Screen {
        rect,
        dpi,
        primary: true,
    }
}

/// A check of the keyboard's apps that takes at most `most`, each ending in `.exe`; other owners as `others`.
fn capped(others: Rule, most: usize) -> Rule {
    Box::new(move |owner: ModuleId, values: &Table| {
        let named = |v: &Value| v.as_str().is_some_and(|i| i.ends_with(EXE));
        let apps = values.get(KEY).and_then(Value::as_array);
        let fits = |l: &Vec<Value>| l.len() <= most && l.iter().all(named);
        (owner.as_str() != OWNER || apps.is_none_or(fits)) && others(owner, values)
    })
}

/// The Add view under a check taking at most `most` apps, x.exe listed, with `ticks` ticked in that order and open.
fn picked(most: usize, ticks: &[&str]) -> SetRig {
    let owners = real();
    let rule = capped(sane(&owners), most);
    let open = ticks.iter().map(|i| app(i, false)).collect();
    let rig = on(SetRig::over(owners, rule), &["x.exe"], open);
    assert!(rig.act(acts::ADD, "", "", 0));
    found(&rig);
    for tick in ticks {
        assert!(rig.act(acts::APP, "", tick, 0), "{tick}");
    }
    rig
}

#[test]
fn each_listed_app_shows_its_id_and_its_windows_icon_while_open() {
    let rig = apps(
        &["scrcpy.exe", "notepad.exe"],
        vec![app("notepad.exe", true)],
    );
    let v = found(&rig);
    let t = en();
    assert_eq!(
        (&v["adding"], &v["line"]),
        (&json!(false), &json!(t.text("set-lists.apps-line")))
    );
    assert_eq!(
        each(&v, "name"),
        [json!("scrcpy.exe"), json!("notepad.exe")]
    );
    assert_eq!(v["rows"][0]["icon"], Json::Null, "closed: the theme's icon");
    let url = v["rows"][1]["icon"].as_str().unwrap();
    let (round, _) = url.strip_prefix(ICON_URL).unwrap().split_once('/').unwrap();
    let serve = |id: &str| rig.rig.hub.settings_app_icon(id);
    assert!(
        serve(&format!("{round}/0")).is_some(),
        "the window's own icon"
    );
    assert!(
        serve(&format!("{round}/9")).is_none(),
        "a place past the list"
    );
    assert!(serve("0/0").is_none() && round != "0", "another round");
    assert_eq!(v["rows"][1]["label"], t.set_remove_item("notepad.exe"));
    assert_eq!(foot(&rig)[0]["name"], t.text("set-control.add"));
    assert_eq!(foot(&rig)[0]["on"], true);
}

#[test]
fn an_empty_list_says_so_and_rows_page_by_the_pages_rows() {
    let rig = apps(&[], Vec::new());
    let v = found(&rig);
    assert_eq!(v["empty"], en().text("set-lists.apps-none"));
    assert_eq!(each(&v, "name"), Vec::<Json>::new());
    let six = ["a", "b", "c", "d", "e", "f"];
    rig.desk.set(id(OWNER), KEY, list(&six));
    assert_eq!(rig.view()["pages"], 2, "five a page");
    assert!(rig.act(acts::PAGE, "", "", 1));
    assert_eq!(each(&rig.view()["apps"], "name"), [json!("f")]);
}

#[test]
fn remove_writes_the_list_without_that_app() {
    let rig = apps(&["scrcpy.exe", "notepad.exe"], Vec::new());
    assert!(rig.act(acts::REMOVE, "", "scrcpy.exe", 0));
    assert_eq!(
        each(&rig.view()["apps"], "name"),
        [json!("notepad.exe")],
        "at once"
    );
    assert!(!rig.act(acts::REMOVE, "", "nope.exe", 0), "no such app");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let values = one(KEY, list(&["notepad.exe"]));
    let want = Request::SetValues {
        owner: id(OWNER),
        values,
    };
    assert_eq!(rig.sent(), [want]);
}

/// The Add view once found, notepad.exe listed and open with game.exe.
fn adding() -> (SetRig, Json) {
    let open = vec![app("notepad.exe", true), app("game.exe", false)];
    let rig = apps(&["notepad.exe"], open);
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = found(&rig);
    (rig, v)
}

#[test]
fn the_add_view_names_each_open_app_by_its_title_and_marks_the_listed() {
    let ((rig, v), t) = (adding(), en());
    assert_eq!(
        (&v["adding"], &v["line"]),
        (&json!(true), &json!(t.text("set-lists.apps-pick")))
    );
    assert_eq!(
        rig.view()["sub"]["name"],
        t.text("set-lists.apps-open"),
        "the crumb"
    );
    assert_eq!(rig.view()["note"], "", "no note, as the mock-up");
    assert_eq!(
        each(&v, "name"),
        [json!("notepad.exe window"), json!("game.exe window")]
    );
    assert_eq!(each(&v, "listed"), [json!(true), json!(false)]);
    assert_eq!(v["rows"][0]["sub"], t.text("set-lists.apps-added"));
    assert_eq!(v["rows"][1]["sub"], "game.exe", "the id under the title");
}

#[test]
fn a_click_ticks_an_open_app_and_add_n_dims_with_no_ticks() {
    let ((rig, _), t) = (adding(), en());
    let add = foot(&rig)[0].clone();
    assert_eq!(
        (&add["act"], &add["on"], &add["lit"]),
        (&json!(acts::ADD), &json!(false), &json!(true))
    );
    assert_eq!(add["name"], t.counted("set-control.add-n", 0));
    assert!(
        !rig.act(acts::APP, "", "notepad.exe", 0),
        "listed: not clickable"
    );
    assert!(rig.act(acts::APP, "", "game.exe", 0));
    assert_eq!(
        each(&rig.view()["apps"], "ticked"),
        [json!(false), json!(true)]
    );
    assert_eq!(foot(&rig)[0]["on"], true);
    assert!(
        rig.act(acts::APP, "", "game.exe", 0),
        "a second click unticks"
    );
    assert_eq!(foot(&rig)[0]["on"], false);
    assert!(!rig.act(acts::ADD, "", "", 0), "Add (0) adds nothing");
}

#[test]
fn add_n_past_the_limit_adds_what_fits_and_the_list_says_why_until_the_next_click() {
    let rig = picked(2, &["game", "a.exe", "b.exe"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = rig.view();
    let names = each(&v["apps"], "name");
    assert_eq!(
        names,
        [json!("x.exe"), json!("a.exe")],
        "game, b.exe left out"
    );
    let (t, note) = (en(), v["note"].as_str().unwrap().to_owned());
    assert!(note.contains(&t.set_left_out(1, "game")), "refused first");
    assert!(note.contains(&t.counted("set-note.full", 2)), "the limit");
    assert!(rig.act(acts::ADD, "", "", 0));
    assert!(rig.act(acts::BACK, "", "", 0));
    assert_eq!(rig.view()["note"], en().text("set-note.applies"), "gone");
}

#[test]
fn add_n_names_and_counts_the_picks_the_owners_check_refuses_while_the_others_go_in() {
    let rig = picked(9, &["game", "a.exe", "chess"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = rig.view();
    let names = each(&v["apps"], "name");
    assert_eq!(
        names,
        [json!("x.exe"), json!("a.exe")],
        "game, chess left out"
    );
    assert_eq!(v["note"], en().set_left_out(2, "game"));
}

#[test]
fn add_n_with_every_pick_refused_says_nothing_changed() {
    let rig = picked(9, &["game"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = rig.view();
    assert_eq!(each(&v["apps"], "name"), [json!("x.exe")]);
    assert_eq!(v["note"], en().text("set-note.refused"));
}

#[test]
fn a_window_opened_again_forgets_what_add_n_left_out() {
    let rig = picked(9, &["game", "a.exe"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    assert_eq!(rig.view()["note"], en().set_left_out(1, "game"));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    assert_eq!(rig.view()["note"], en().text("set-note.applies"));
}
