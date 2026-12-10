//! The Settings window's own side of the hub: the gear key and the tray ask it to open, a guard run spares it by the
//! title it carries and never takes its focus, the header names the section and its buttons, Close and Minimise give
//! the focus back, and its place is kept.

use super::SetRig;
use crate::logs::lines_of;
use crate::{Rig, voice};
use kx_module_api::ports::{Point, SettingsOpen};
use kx_platform::ui::FocusToken;
use kx_platform_fake::GuardCall;
use kx_ui::i18n::keys::{SET_CLOSE, SET_GRIP, SET_MINIMISE, WINDOW_SETTINGS};
use kx_ui::{Mode, SettingsWake, UiSettings, settings_acts as acts};
use serde_json::{Value as Json, json};
use std::sync::{Arc, Mutex};
use toml::Value;

/// Two other apps' windows, as the guard names them.
const MAIL: FocusToken = FocusToken::new(7);
const NOTES: FocusToken = FocusToken::new(9);

/// Each wake the Settings object hears from now on.
fn wakes(rig: &Rig) -> Arc<Mutex<Vec<SettingsWake>>> {
    let woken = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&woken);
    rig.hub
        .set_settings_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    woken
}

/// Every give-back the guard took, with what may keep the focus and where it went.
fn backs(rig: &Rig) -> Vec<GuardCall> {
    let calls = rig.guard.calls().into_iter();
    calls
        .filter(|c| matches!(c, GuardCall::GiveBack(..)))
        .collect()
}

#[test]
fn the_gear_key_and_the_tray_ask_the_window_to_open_even_with_no_keyboard() {
    let rig = Rig::new();
    let woken = wakes(&rig);
    let heard = voice::heard(&rig);
    heard.bus.publish(&SettingsOpen).unwrap();
    rig.hub.settings_ask();
    rig.hub.settings_ask();
    let want = [SettingsWake::Open; 3];
    assert_eq!(*woken.lock().unwrap(), want, "edges 8 and 9: each ask");
}

#[test]
fn the_header_names_the_section_shown_and_its_buttons_in_the_keyboards_language() {
    let r = SetRig::new();
    let v = r.view();
    let t = r.rig.hub.i18n();
    let title = v["title"].as_str().unwrap();
    assert!(!title.is_empty());
    assert_eq!(v["header"], t.set_header(title).as_str());
    assert!(v["header"].as_str().unwrap().contains(title));
    let names = [SET_MINIMISE, SET_CLOSE, SET_GRIP].map(|k| Json::from(t.text(k)));
    let shown = ["minimise", "close", "grip"].map(|k| v["names"][k].clone());
    assert_eq!(shown, names);
    assert_eq!(r.rig.hub.settings_title(), t.text(WINDOW_SETTINGS));
}

#[test]
fn a_guard_run_spares_the_settings_window_and_never_takes_its_focus() {
    let rig = Rig::new();
    rig.guard.set_count(1);
    rig.guard.set_last_front(Some(MAIL));
    assert!(!rig.hub.guard(1, None));
    let title = rig.hub.i18n().text(WINDOW_SETTINGS);
    let calls = rig.guard.calls();
    let spared = calls.iter().any(|c| match c {
        GuardCall::GuardOwn(spare, _) => spare.contains(&title),
        _ => false,
    });
    assert!(spared, "{calls:?}");
    assert_eq!(backs(&rig), [GuardCall::GiveBack(Some(title), Some(MAIL))]);
}

#[test]
fn close_writes_what_waits_and_gives_the_focus_to_the_last_front_window_as_it_is_then() {
    let r = SetRig::new();
    r.rig.guard.set_last_front(Some(MAIL));
    let slow = r.find("slow");
    let owner = slow["owner"].as_str().unwrap();
    assert!(r.act(acts::STEP, owner, "slow", 1));
    r.rig.guard.set_last_front(Some(NOTES));
    r.rig.hub.settings_close();
    assert_eq!(r.sent().len(), 1, "the waiting write went at once");
    let want = [GuardCall::GiveBack(None, Some(NOTES))];
    assert_eq!(backs(&r.rig), want, "edge 6: never the window that closed");
}

#[test]
fn the_hub_knows_the_window_open_from_its_open_to_its_close() {
    let rig = Rig::new();
    assert!(!rig.hub.settings_is_open(), "never opened");
    rig.hub.settings_open();
    assert!(rig.hub.settings_is_open());
    rig.hub.settings_close();
    assert!(!rig.hub.settings_is_open(), "closed");
}

#[test]
fn close_with_no_other_app_left_gives_the_focus_to_none_of_ours() {
    let r = SetRig::new();
    r.rig.hub.settings_close();
    assert_eq!(backs(&r.rig), [GuardCall::GiveBack(None, None)]);
}

#[test]
fn minimise_gives_the_focus_back_and_leaves_the_writes_to_their_quiet() {
    let r = SetRig::new();
    r.rig.guard.set_last_front(Some(MAIL));
    let slow = r.find("slow");
    assert!(r.act(acts::STEP, slow["owner"].as_str().unwrap(), "slow", 1));
    r.rig.hub.settings_minimised();
    assert_eq!(backs(&r.rig), [GuardCall::GiveBack(None, Some(MAIL))]);
    assert!(r.sent().is_empty(), "the window stays open");
}

#[test]
fn the_window_keeps_the_place_it_was_moved_to() {
    let (rig, _face, host) = Rig::with_face();
    let spot = || serde_json::from_str::<Json>(&rig.hub.settings_spot()).unwrap();
    assert_eq!(spot(), Json::Null, "centred on the keyboard's screen");
    rig.hub.settings_moved(Point { x: -40, y: 120 });
    assert_eq!(spot(), json!({ "x": -40, "y": 120 }));
    let saved = host.sink.section();
    let at = ["settings_x", "settings_y", "settings_placed"].map(|k| saved[k].clone());
    let want = [Value::from(-40), Value::from(120), Value::from(true)];
    assert_eq!(at, want);
}

/// A place the settings cannot be written with holds this run, saves nothing, and the log names only the keys.
#[test]
fn a_move_the_settings_cannot_carry_holds_this_run_and_logs_the_keys_alone() {
    let mut r = SetRig::new();
    let mut bad = UiSettings::from_defaults().unwrap();
    bad.tip_ms = u64::MAX;
    r.rig.hub.attach(bad, r.face.clone(), r.host.handle());
    let writes = r.host.sink.writes().len();
    let warned = lines_of(|| r.rig.hub.settings_moved(Point { x: 31, y: 47 }));
    assert_eq!(warned.len(), 1, "{warned:?}");
    for key in ["settings_x", "settings_y", "settings_placed"] {
        assert!(warned[0].contains(key), "{warned:?}");
    }
    assert!(
        !warned[0].contains("31") && !warned[0].contains("47"),
        "{warned:?}"
    );
    assert_eq!(r.host.sink.writes().len(), writes, "nothing saved");
    let spot: Json = serde_json::from_str(&r.rig.hub.settings_spot()).unwrap();
    assert_eq!(spot, json!({ "x": 31, "y": 47 }), "it holds this run");
}

/// A language change lands before QML reads the window again: a guard run spares, and keeps the focus with, the title
/// the window still carries, so it is never made a no-focus window (never trap the owner).
#[test]
fn a_guard_run_before_qml_reads_a_new_language_spares_the_title_the_window_carries() {
    let mut r = SetRig::new();
    let carried = r.rig.hub.settings_title_shown();
    r.lang("fr");
    assert_ne!(r.rig.hub.settings_title(), carried, "French now");
    r.rig.guard.set_count(1);
    r.rig.guard.set_last_front(Some(MAIL));
    assert!(!r.rig.hub.guard(1, None));
    let calls = r.rig.guard.calls();
    let spared = calls.iter().any(|c| match c {
        GuardCall::GuardOwn(spare, _) => spare.contains(&carried),
        _ => false,
    });
    assert!(spared, "{calls:?}");
    assert_eq!(
        backs(&r.rig),
        [GuardCall::GiveBack(Some(carried), Some(MAIL))]
    );
}

/// Before the desk, or while a wake lands during a stop, the view is null; the header's buttons keep their names.
#[test]
fn the_header_buttons_have_names_even_with_no_view() {
    let rig = Rig::new();
    assert_eq!(rig.hub.settings_view(), "null");
    let head: Json = serde_json::from_str(&rig.hub.settings_head()).unwrap();
    let t = rig.hub.i18n();
    let names = [SET_MINIMISE, SET_CLOSE, SET_GRIP].map(|k| Json::from(t.text(k)));
    assert_eq!(
        ["minimise", "close", "grip"].map(|k| head[k].clone()),
        names
    );
}

/// Edge 13: the keyboard restarts under the open window, which keeps its section and place and the focus, and a
/// minimised keyboard comes back as its bubble.
#[test]
fn a_keyboard_restart_keeps_the_window_where_it_was() {
    let mut r = SetRig::new();
    r.go("sounds");
    r.rig.hub.settings_moved(Point { x: 30, y: 40 });
    r.rig.hub.keep_mode(Mode::Minimised);
    r.rig.hub.detach();
    // The `ui` module starts again on its settings file, as the save left it.
    let mut file = toml::Table::try_from(UiSettings::from_defaults().unwrap()).unwrap();
    file.extend(r.host.sink.section());
    let saved: UiSettings = toml::Value::Table(file).try_into().unwrap();
    r.rig.hub.attach(saved, r.face.clone(), r.host.handle());
    assert_eq!(r.view()["section"], "sounds");
    let spot: Json = serde_json::from_str(&r.rig.hub.settings_spot()).unwrap();
    assert_eq!(spot, json!({ "x": 30, "y": 40 }));
    assert!(backs(&r.rig).is_empty(), "the focus stays with it");
    assert_eq!(r.rig.hub.mode(), Mode::Minimised);
}
