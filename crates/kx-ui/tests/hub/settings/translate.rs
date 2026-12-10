//! Translate into: the band shows the strip with Translate's badge and tip, then the owner's languages in
//! the user's order as radio rows, five a page, the keyboard's own marked and the chosen one on, while a saved language
//! not offered shows none chosen; a click writes `translate_to` once, a language not offered, the chosen one or a newer
//! section changes nothing; the sites row lists the owner's sites by name.

use super::{SetRig, en, id, one, quiet};
use kx_ui::Request;
use kx_ui::i18n::keys::SEL_NAME;
use kx_ui::settings_acts as acts;
use serde_json::{Value as Json, json};
use toml::Value;

/// The owner and the row that opens the page.
const ROW: (&str, &str) = ("selection", "translate_to");

/// The window on Translate into, the keyboard having layouts in `layouts`.
fn opened(layouts: &[&str]) -> SetRig {
    let rig = SetRig::new();
    rig.face.set_langs(layouts);
    rig.go(ROW.0);
    assert!(
        rig.act(acts::OPEN, ROW.0, ROW.1, 0),
        "the row opens the page"
    );
    rig
}

/// The page's part of the view.
fn page(rig: &SetRig) -> Json {
    rig.view()["translate"].clone()
}

/// `codes` as owned texts.
fn strs(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|&c| c.to_owned()).collect()
}

/// The codes of the rows shown, and the ones marked as the keyboard's.
fn codes(rig: &SetRig) -> (Vec<String>, Vec<String>) {
    let rows = page(rig)["rows"].as_array().unwrap().clone();
    let code = |r: &Json| r["code"].as_str().unwrap().to_owned();
    let yours = rows.iter().filter(|r| r["yours"] != "").map(code).collect();
    (rows.iter().map(code).collect(), yours)
}

#[test]
fn the_band_names_the_strip_and_shows_its_keycaps_with_no_badge_nor_tip_before_a_choice() {
    let rig = opened(&["en"]);
    let (v, t) = (rig.view(), en());
    let band = &v["translate"]["band"];
    assert_eq!(band["title"], t.text(SEL_NAME));
    assert_eq!(
        band["hint"],
        t.set_hint(kx_module_api::page::Section::Selection, ROW.1)
    );
    let ids: Vec<&str> = band["caps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["copy", "cut", "paste", "translate"]);
    assert_eq!(
        (&band["caps"][3]["badge"], &band["caps"][3]["tip"]),
        (&json!(""), &json!("")),
        "no target, and no tip repeats a word the band shows"
    );
}

#[test]
fn the_rows_follow_the_users_order_five_a_page() {
    let rig = opened(&["en", "tr", "fr", "ar"]);
    let (v, t) = (rig.view(), en());
    let (shown, yours) = codes(&rig);
    assert_eq!(
        (shown, yours),
        (
            strs(&["en", "fr", "ar", "tr", "de"]),
            strs(&["en", "fr", "ar", "tr"])
        )
    );
    let first = &v["translate"]["rows"][0];
    assert_eq!(
        (&first["badge"], &first["own"], &first["name"]),
        (&json!("EN"), &json!("English"), &json!("English"))
    );
    assert_eq!(first["yours"], t.text("set-lists.yours"));
    assert_eq!(
        (&v["pages"], &first["on"]),
        (&json!(5), &json!(false)),
        "21 languages, five a page, none chosen"
    );
    assert!(rig.act(acts::PAGE, "", "", 1));
    assert_eq!(codes(&rig).0, ["es", "it", "pt", "nl", "pl"]);
}

#[test]
fn the_chosen_language_is_on_and_the_band_names_it() {
    let rig = opened(&["en"]);
    rig.desk.set(id(ROW.0), ROW.1, Value::String("ar".into()));
    let v = page(&rig);
    let on: Vec<&Json> = v["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["on"] == true)
        .collect();
    assert_eq!(on.len(), 1);
    assert_eq!(
        (&on[0]["code"], &on[0]["own"]),
        (&json!("ar"), &json!("العربية"))
    );
    let cap = &v["band"]["caps"][3];
    assert_eq!(
        (&cap["badge"], &cap["tip"]),
        (&json!("AR"), &json!("Translate into Arabic"))
    );
}

#[test]
fn a_saved_language_counts_only_when_offered_in_any_letter_case() {
    let rig = opened(&["en"]);
    let shown = |saved: &str| {
        rig.desk.set(id(ROW.0), ROW.1, Value::String(saved.into()));
        let v = page(&rig);
        let rows = v["rows"].as_array().unwrap().clone();
        let on: Vec<Json> = rows.iter().filter(|r| r["on"] == true).cloned().collect();
        (on, v["band"]["caps"][3]["badge"].clone())
    };
    for gone in ["he", "xx"] {
        assert_eq!(shown(gone), (vec![], json!("")), "{gone}: none chosen");
    }
    let (on, badge) = shown("AR");
    assert_eq!(
        (on.len(), &on[0]["code"], badge),
        (1, &json!("ar"), json!("AR"))
    );
}

#[test]
fn the_rows_and_the_band_speak_the_keyboards_language_and_names_stay_their_own() {
    let mut rig = opened(&["en", "fr"]);
    rig.desk.set(id(ROW.0), ROW.1, Value::String("de".into()));
    rig.lang("fr");
    let v = page(&rig);
    let ar = &v["rows"][2];
    assert_eq!(
        (&ar["own"], &ar["name"], &ar["yours"]),
        (&json!("العربية"), &json!("Arabe"), &json!(""))
    );
    assert_eq!(v["rows"][1]["yours"], "Votre clavier");
    assert_eq!(v["band"]["caps"][3]["tip"], "Traduire en allemand");
}

#[test]
fn a_click_writes_the_language_once_and_shows_it_chosen_at_once() {
    let rig = opened(&["en"]);
    assert!(rig.act(acts::LANG, "", "zh", 0));
    assert!(!rig.act(acts::LANG, "", "zh", 0), "chosen already");
    assert!(!rig.act(acts::LANG, "", "xx", 0), "not offered");
    assert!(
        rig.act(acts::PAGE, "", "", 1)
            && rig.act(acts::PAGE, "", "", 1)
            && rig.act(acts::PAGE, "", "", 1)
    );
    let zh = page(&rig)["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["code"] == "zh")
        .cloned()
        .unwrap();
    assert_eq!(zh["on"], true, "the wait shows");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let want = Request::SetValues {
        owner: id(ROW.0),
        values: one(ROW.1, Value::String("zh".into())),
    };
    assert_eq!(rig.sent(), [want]);
}

#[test]
fn a_section_a_newer_version_saved_takes_no_click() {
    let rig = opened(&["en"]);
    rig.desk.newer(id(ROW.0));
    assert!(!rig.act(acts::LANG, "", "fr", 0));
    assert_eq!(rig.view()["readOnly"], true);
}

#[test]
fn the_sites_row_lists_the_owners_sites_by_their_names() {
    let rig = SetRig::new();
    let row = rig.find("translate_site");
    let choices = row["choices"].as_array().unwrap();
    assert_eq!(choices.len(), 1);
    assert_eq!(
        (&choices[0]["id"], &choices[0]["label"], &choices[0]["on"]),
        (&json!("google"), &json!("Google Translate"), &json!(true))
    );
}
