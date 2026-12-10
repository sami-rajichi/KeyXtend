//! Keyboard parts (P13): four switches from two owners, the top bar's parts in `[ui] bar_hide` and the side block in
//! the keyboard's `side`; the side block's hint while off; the live preview and the room for word chips.

use super::{Rule, SetRig, en, id, one, quiet, real, sane};
use kx_module_api::Bus;
use kx_module_api::ports::ChipRoom;
use kx_test_support::host::FakeCore;
use kx_ui::settings_acts as acts;
use kx_ui::{BAR_HIDE, Request};
use serde_json::{Value as Json, json};
use std::sync::{Arc, Mutex};
use toml::Value;

/// The keyboard owner and its side block's key, which opens the page.
const OWNER: &str = "keyboard";
const SIDE: &str = "side";

/// The most chips the test's prediction takes, as its own check keeps `chips`.
const TOP: i64 = 7;

/// The window on Keyboard parts, over a desk whose prediction keeps 3 to `TOP` chips.
fn parts() -> SetRig {
    parts_to(TOP)
}

/// The window on Keyboard parts, over a desk whose prediction keeps 3 to `top` chips.
fn parts_to(top: i64) -> SetRig {
    let owners = real();
    let others = sane(&owners);
    let rule: Rule = Box::new(move |owner, values| {
        let chips = values.get("chips").and_then(Value::as_integer);
        let fits = owner.as_str() != "predict" || chips.is_some_and(|c| (3..=top).contains(&c));
        fits && others(owner, values)
    });
    let rig = SetRig::over(owners, rule);
    rig.go(OWNER);
    assert!(rig.act(acts::OPEN, OWNER, SIDE, 0));
    rig
}

/// The Parts view now.
fn view(rig: &SetRig) -> Json {
    rig.view()["parts"].clone()
}

/// The part row keyed `key`.
fn part(rig: &SetRig, key: &str) -> Json {
    let v = view(rig);
    let rows = v["rows"].as_array().unwrap();
    rows.iter().find(|r| r["key"] == key).unwrap().clone()
}

/// Flips part `key` of `owner`.
fn flip(rig: &SetRig, owner: &str, key: &str) -> bool {
    rig.act(acts::PART, owner, key, 0)
}

/// `[ui] bar_hide` as the host's sink saved it.
fn hidden(rig: &SetRig) -> Value {
    rig.host.sink.section()[BAR_HIDE].clone()
}

#[test]
fn the_page_shows_four_switches_from_two_owners_all_on() {
    let rig = parts();
    let v = view(&rig);
    let rows = v["rows"].as_array().unwrap();
    let keys: Vec<&Json> = rows.iter().map(|r| &r["key"]).collect();
    assert_eq!(keys, ["sizes", "mode", "word_menu", SIDE]);
    let owners: Vec<&Json> = rows.iter().map(|r| &r["owner"]).collect();
    assert_eq!(owners, ["ui", "ui", "ui", OWNER]);
    assert!(rows.iter().all(|r| r["on"] == true));
    assert_eq!(
        (&rows[0]["label"], &rows[0]["hint"]),
        (&json!("Size buttons"), &json!("The −/+ lens and S M L."))
    );
    assert_eq!(rig.view()["sub"]["name"], "Keyboard parts", "the crumb");
    assert_eq!(
        v["preview"]["note"],
        "The grip, Minimise, Close and the corner handle always stay."
    );
}

#[test]
fn a_top_bar_part_writes_ui_bar_hide_and_the_side_block_the_keyboard() {
    let rig = parts();
    assert!(flip(&rig, "ui", "word_menu"));
    assert!(flip(&rig, "ui", "sizes"));
    assert_eq!(part(&rig, "word_menu")["on"], false, "shown at once");
    assert!(flip(&rig, OWNER, SIDE));
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let want = Value::try_from(["sizes", "word_menu"]).unwrap();
    assert_eq!(hidden(&rig), want, "in the parts' order");
    let side = one(SIDE, Value::Boolean(false));
    assert_eq!(
        rig.sent(),
        [Request::SetValues {
            owner: id(OWNER),
            values: side
        }]
    );
    assert!(flip(&rig, "ui", "sizes"));
    assert_eq!(part(&rig, "sizes")["on"], true);
    assert!(!flip(&rig, "ui", "close"), "Close always stays");
    assert!(!flip(&rig, OWNER, "size"), "only the page's own switch");
}

#[test]
fn with_the_side_block_off_its_hint_says_settings_opens_from_the_tray() {
    let rig = parts();
    assert_eq!(part(&rig, SIDE)["hint"], "The mouse keys block.");
    flip(&rig, OWNER, SIDE);
    assert_eq!(
        part(&rig, SIDE)["hint"],
        "Without the side block, Settings opens from the tray."
    );
    assert_eq!(view(&rig)["preview"]["side"], false);
}

/// The chips the preview draws, one per sample word.
fn chips(preview: &Json) -> i64 {
    i64::try_from(preview["words"].as_array().unwrap().len()).unwrap()
}

#[test]
fn the_preview_follows_the_switches_and_each_part_beside_the_lane_adds_a_chip() {
    let rig = parts();
    let pv = |rig: &SetRig| view(rig)["preview"].clone();
    let p = pv(&rig);
    assert_eq!(
        (&p["sizes"], &p["mode"], &p["wordMenu"], &p["side"]),
        (&json!(true), &json!(true), &json!(true), &json!(true))
    );
    assert_eq!(
        (chips(&p), &p["room"]),
        (5, &json!("Room for 5 word chips"))
    );
    flip(&rig, "ui", "mode");
    let p = pv(&rig);
    assert_eq!((&p["mode"], chips(&p)), (&json!(false), 5), "past the lane");
    flip(&rig, "ui", "word_menu");
    assert_eq!(chips(&pv(&rig)), 6);
    flip(&rig, "ui", "sizes");
    assert_eq!(chips(&pv(&rig)), 7);
    rig.desk.set(id("predict"), "chips", Value::Integer(TOP));
    assert_eq!(
        chips(&pv(&rig)),
        TOP,
        "never past the top of the chips' range"
    );
}

#[test]
fn a_saved_bar_part_tells_prediction_the_new_room() {
    let rig = parts();
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let rooms = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&rooms);
    let _ear = bus
        .subscribe(move |e: &ChipRoom| seen.lock().unwrap().push(e.extra))
        .unwrap();
    let _subs = rig.rig.hub.listen(&bus).unwrap();
    flip(&rig, "ui", "word_menu");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    assert_eq!(rooms.lock().unwrap().last(), Some(&1));
}

#[test]
fn the_sample_words_start_again_when_the_lane_offers_more_chips() {
    let words = en().set_words().len();
    let top = i64::try_from(words + 2).unwrap();
    let rig = parts_to(top);
    rig.desk.set(id("predict"), "chips", Value::Integer(top));
    let p = view(&rig)["preview"].clone();
    assert_eq!(chips(&p), top);
    let shown = p["words"].as_array().unwrap();
    assert_eq!(shown.len(), words + 2, "a word on every chip");
    assert_eq!(shown[words], shown[0]);
}

#[test]
fn each_switch_shows_read_only_while_its_owner_s_section_is_from_a_newer_version() {
    let rig = parts();
    rig.desk.newer(kx_ui::ID);
    let read_only = |rig: &SetRig, key: &str| part(rig, key)["readOnly"].clone();
    assert_eq!(read_only(&rig, "sizes"), true, "plan edge 4");
    assert_eq!(read_only(&rig, SIDE), false, "the keyboard's own section");
    assert_eq!(rig.view()["readOnly"], true, "the footer says why");
    assert!(!flip(&rig, "ui", "sizes"));
    assert!(flip(&rig, OWNER, SIDE));
    let rig = parts();
    rig.desk.newer(id(OWNER));
    assert_eq!(read_only(&rig, SIDE), true);
    assert_eq!(read_only(&rig, "mode"), false);
    assert!(!flip(&rig, OWNER, SIDE));
}
