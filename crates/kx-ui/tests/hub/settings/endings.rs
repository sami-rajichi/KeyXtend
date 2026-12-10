//! Email endings (edge 12): each ending with Remove, the count note from the owner's own limit and Add dimmed there;
//! Add opens the typed line, whose check passes an ending like name.com and refuses one listed in any letter case, one
//! not like name.com and one past the limit, each with its own note; Add writes it, and Cancel leaves it unwritten.

use super::{SetRig, en, id, one, quiet, real};
use crate::rule::{ENDINGS, endings, sane};
use kx_module_api::page::Section;
use kx_ui::Request;
use kx_ui::settings_acts as acts;
use serde_json::{Value as Json, json};
use toml::Value;

/// The limit the tests' rule holds, not the module's, so the note shows it is read from the check.
const MOST: usize = 7;

/// `items` as the list's value.
fn list(items: &[&str]) -> Value {
    Value::Array(items.iter().map(|i| Value::from(*i)).collect())
}

/// `n` endings, each like name.com.
fn many(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("site{i}.org")).collect()
}

/// The window on Email endings, listing `items`, its owner's check holding `MOST` at most.
fn endings_of(items: &[&str]) -> SetRig {
    endings_with(items, MOST)
}

/// The window on Email endings, listing `items`, its owner's check holding `most` at most.
fn endings_with(items: &[&str], most: usize) -> SetRig {
    let owners = real();
    let rule = endings(sane(&owners), most);
    let rig = SetRig::over(owners, rule);
    rig.desk.set(id(ENDINGS.0), ENDINGS.1, list(items));
    rig.go(ENDINGS.0);
    assert!(rig.act(acts::OPEN, ENDINGS.0, ENDINGS.1, 0));
    rig
}

/// The rows' names, in order.
fn names(rig: &SetRig) -> Vec<Json> {
    let v = rig.view()["endings"].clone();
    let rows = v["rows"].as_array().unwrap();
    rows.iter().map(|r| r["name"].clone()).collect()
}

/// The typed line's `ok` and its check's words, once `text` is typed.
fn typed(rig: &SetRig, text: &str) -> (Json, Json) {
    assert!(rig.act(acts::TYPE, "", text, 0));
    let line = rig.view()["endings"]["typed"].clone();
    (line["ok"].clone(), line["check"].clone())
}

/// What the waiting writes send.
fn flushed(rig: &SetRig) -> Vec<Request> {
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    rig.sent()
}

#[test]
fn each_ending_shows_with_remove_and_the_count_reads_the_owners_limit() {
    let rig = endings_of(&["gmail.com", "free.fr"]);
    let (v, t) = (rig.view(), en());
    assert_eq!(names(&rig), [json!("gmail.com"), json!("free.fr")]);
    let e = &v["endings"];
    assert_eq!(
        e["line"],
        t.set_hint(Section::Predict, ENDINGS.1),
        "the row's own hint"
    );
    assert_eq!(e["rows"][0]["label"], t.set_remove_item("gmail.com"));
    assert_eq!(v["note"], t.set_endings(2, MOST));
    assert_eq!(
        (&v["acts"][0]["act"], &v["acts"][0]["on"]),
        (&json!(acts::ADD), &json!(true))
    );
    let icons = kx_theme::Themes::shipped().unwrap().icons.settings.lists;
    assert_eq!(v["noteIcon"], icons.ending);
}

#[test]
fn add_dims_at_the_limit_and_endings_page_by_the_pages_rows() {
    let full = many(MOST);
    let rig = endings_of(&full.iter().map(String::as_str).collect::<Vec<_>>());
    let v = rig.view();
    assert_eq!(v["note"], en().set_endings(MOST, MOST));
    assert_eq!(v["acts"][0]["on"], false, "at the limit");
    assert!(!rig.act(acts::ADD, "", "", 0), "no typed line");
    assert_eq!(v["pages"], 2, "five a page");
}

#[test]
fn the_typed_line_checks_each_text_as_it_is_typed() {
    let rig = endings_of(&["gmail.com"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    let (v, t) = (rig.view(), en());
    let line = &v["endings"]["typed"];
    assert_eq!(line["name"], t.text("set-lists.ending-new"));
    assert_eq!(
        v["sub"]["name"],
        t.text("set-lists.ending-new"),
        "the crumb"
    );
    assert_eq!(line["hint"], t.text("set-lists.ending-type"));
    assert_eq!((&line["ok"], &line["text"]), (&json!(false), &json!("")));
    let bad = json!(t.text("set-note.invalid-ending"));
    assert_eq!(typed(&rig, "proton"), (json!(false), bad));
    assert_eq!(rig.view()["acts"][1]["on"], false, "Add dims");
    let field = rig.view()["endings"]["typed"]["text"].clone();
    assert_eq!(field, "proton", "the field shows what Add would add");
    let ok = json!(t.text("set-lists.ending-ok"));
    assert_eq!(typed(&rig, "proton.me"), (json!(true), ok));
    let acts_now = rig.view()["acts"].clone();
    assert_eq!(
        (&acts_now[0]["act"], &acts_now[0]["on"]),
        (&json!(acts::BACK), &json!(true))
    );
    assert_eq!(
        (&acts_now[1]["act"], &acts_now[1]["on"]),
        (&json!(acts::ADD), &json!(true))
    );
    let listed = json!(t.text("set-note.listed"));
    assert_eq!(
        typed(&rig, "GMAIL.com"),
        (json!(false), listed),
        "any letter case"
    );
}

#[test]
fn an_ending_past_the_limit_is_refused_with_its_note_naming_the_limit() {
    let six = many(MOST - 1);
    let rig = endings_of(&six.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(rig.act(acts::ADD, "", "", 0));
    assert_eq!(typed(&rig, "new.org").0, json!(true));
    let over = many(MOST + 2);
    rig.desk
        .set(id(ENDINGS.0), ENDINGS.1, Value::try_from(over).unwrap());
    let full_note = json!(en().counted("set-note.full", MOST));
    assert_eq!(
        typed(&rig, "new.org"),
        (json!(false), full_note),
        "the limit, not the list's length"
    );
    assert!(!rig.act(acts::ADD, "", "", 0));
}

#[test]
fn a_check_with_no_limit_shows_no_count_and_add_stays_on() {
    let rig = endings_with(&["gmail.com"], usize::MAX);
    let v = rig.view();
    assert_eq!(v["note"], en().text("set-note.applies"), "no count");
    assert_eq!(v["acts"][0]["on"], true);
    assert!(rig.act(acts::ADD, "", "", 0), "the typed line opens");
}

#[test]
fn add_writes_the_ending_and_cancel_leaves_without_one() {
    let rig = endings_of(&["gmail.com"]);
    assert!(rig.act(acts::ADD, "", "", 0));
    typed(&rig, "proton.me");
    assert!(rig.act(acts::ADD, "", "", 0));
    assert_eq!(
        rig.view()["endings"]["typed"],
        Json::Null,
        "back to the list"
    );
    assert_eq!(names(&rig), [json!("gmail.com"), json!("proton.me")]);
    let values = one(ENDINGS.1, list(&["gmail.com", "proton.me"]));
    let want = Request::SetValues {
        owner: id(ENDINGS.0),
        values,
    };
    assert_eq!(flushed(&rig), [want]);
    assert!(rig.act(acts::ADD, "", "", 0));
    typed(&rig, "free.fr");
    assert!(rig.act(acts::BACK, "", "", 0), "Cancel");
    assert_eq!(rig.view()["sub"]["id"], "endings");
    assert_eq!(names(&rig).len(), 2);
    assert!(flushed(&rig).is_empty(), "nothing written");
}

#[test]
fn remove_writes_the_endings_without_that_one() {
    let rig = endings_of(&["gmail.com", "free.fr"]);
    assert!(rig.act(acts::REMOVE, "", "gmail.com", 0));
    assert_eq!(names(&rig), [json!("free.fr")]);
    let values = one(ENDINGS.1, list(&["free.fr"]));
    let want = Request::SetValues {
        owner: id(ENDINGS.0),
        values,
    };
    assert_eq!(flushed(&rig), [want]);
}
