//! The view per section, page and language over the real page files; rows of several owners merged by order; the pager;
//! a newer section read-only (edge 4); Custom kept (edge 3); sourced choices and the marks' own names.

use super::{SetRig, en, id, real, sane};
use kx_module_api::page::{Action, Choices, Control, Page, Section};
use kx_module_api::ports::{OwnerSection, SectionState};
use kx_ui::i18n::spelled;
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use toml::Value;

/// Every text in `json`, keys aside.
fn texts(json: &Json, out: &mut Vec<String>) {
    match json {
        Json::String(s) => out.push(s.clone()),
        Json::Array(items) => items.iter().for_each(|i| texts(i, out)),
        Json::Object(map) => map.values().for_each(|v| texts(v, out)),
        _ => {}
    }
}

/// Checks the page shown: at most `per` rows, each named and hinted, every text filled, Western digits only.
fn check_page(view: &Json, per: usize, tag: &str) {
    let rows = view["rows"].as_array().unwrap();
    assert!(rows.len() <= per, "{tag}: {} rows", rows.len());
    for row in rows {
        for part in ["label", "hint"] {
            assert!(!row[part].as_str().unwrap().is_empty(), "{tag}: {row}");
        }
    }
    let mut all = Vec::new();
    texts(view, &mut all);
    for text in all {
        assert!(!text.contains('{'), "{tag}: a placeholder in {text:?}");
        let eastern = text.chars().any(|c| ('\u{660}'..='\u{669}').contains(&c));
        assert!(!eastern, "{tag}: Eastern digits in {text:?}");
    }
    let (at, pages) = (
        view["page"].as_u64().unwrap(),
        view["pages"].as_u64().unwrap(),
    );
    assert!(at < pages, "{tag}");
    assert!(
        view["pageText"]
            .as_str()
            .unwrap()
            .contains(&(at + 1).to_string()),
        "{tag}"
    );
}

#[test]
fn every_section_and_page_reads_in_each_language() {
    let mut rig = SetRig::new();
    let per = rig.rig.hub.settings().page_rows;
    for tag in ["en", "fr", "ar"] {
        rig.lang(tag);
        for section in Section::ALL {
            let name = spelled(section);
            rig.go(&name);
            for advanced in [false, true] {
                if advanced && !rig.act(acts::ADVANCED, "", "", 0) {
                    continue;
                }
                loop {
                    let view = rig.view();
                    assert_eq!(view["rtl"], tag == "ar", "{tag}");
                    assert_eq!(view["rail"].as_array().unwrap().len(), Section::ALL.len());
                    assert_eq!(view["section"], name.as_str());
                    check_page(&view, per, &format!("{tag} {name} {advanced}"));
                    if !rig.act(acts::PAGE, "", "", 1) {
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn the_rail_lights_the_section_shown_and_names_its_icon() {
    let rig = SetRig::new();
    rig.go("scroll");
    let view = rig.view();
    let rail = view["rail"].as_array().unwrap();
    let lit: Vec<&Json> = rail.iter().filter(|r| r["on"] == true).collect();
    assert_eq!(lit.len(), 1);
    assert_eq!(lit[0]["id"], "scroll");
    assert_eq!(
        lit[0]["icon"], "scroll",
        "the icon's key in the Settings icons"
    );
    assert_eq!(view["title"], en().set_section(Section::Scroll));
    assert_eq!(rail[0]["id"], "look", "the design's order");
}

#[test]
fn every_section_and_act_has_a_settings_icon() {
    let icons = kx_theme::Themes::shipped().unwrap().icons.settings;
    let keys = |map: &BTreeMap<String, String>| map.keys().cloned().collect::<BTreeSet<_>>();
    let (sections, acts) = (Section::ALL.map(spelled), Action::ALL.map(spelled));
    assert_eq!(keys(&icons.sections), BTreeSet::from(sections));
    assert_eq!(keys(&icons.acts), BTreeSet::from(acts));
}

/// A made-up owner with one switch on the Scroll page, between the slow and fast speeds.
const EXTRA: &str =
    "[[rows]]\nkey = \"tilt\"\nkind = \"switch\"\nsection = \"scroll\"\norder = 15\n";

#[test]
fn rows_of_several_owners_merge_by_order() {
    let mut owners = real();
    let values = super::one("tilt", Value::Boolean(true));
    owners.push(OwnerSection {
        owner: id("extra"),
        page: Some(Arc::new(Page::parse(EXTRA).unwrap())),
        values: values.clone(),
        defaults: values,
        state: SectionState::Editable,
        offers: Arc::default(),
    });
    let rule = sane(&owners);
    let rig = SetRig::over(owners, rule);
    rig.go("scroll");
    let view = rig.view();
    let rows = view["rows"].as_array().unwrap();
    let keys: Vec<&str> = rows.iter().map(|r| r["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["slow", "tilt", "fast", "limit_s", "stop_at_end"]);
    assert_eq!(rows[1]["owner"], "extra");
    assert_eq!(view["pages"], 2, "six rows at five a page");
}

#[test]
fn a_page_holds_page_rows_and_the_pager_turns_within_its_pages() {
    let rig = SetRig::new();
    rig.go("clipboard");
    assert!(rig.act(acts::ADVANCED, "", "", 0));
    let first = rig.view();
    let pages = first["pages"].as_u64().unwrap();
    assert!(
        pages > 1,
        "the clipboard's Advanced page takes more than one page"
    );
    assert_eq!(first["pageText"], format!("1 of {pages}"));
    assert!(!rig.act(acts::PAGE, "", "", -1), "no page before the first");
    for _ in 1..pages {
        assert!(rig.act(acts::PAGE, "", "", 1));
    }
    assert!(!rig.act(acts::PAGE, "", "", 1), "no page after the last");
    assert!(rig.act(acts::BACK, "", "", 0), "Back leaves Advanced");
    assert_eq!(rig.view()["advanced"], false);
    assert_eq!(rig.view()["page"], 0);
}

#[test]
fn a_newer_section_shows_read_only_and_changes_nothing() {
    let rig = SetRig::new();
    rig.desk.newer(id("scroll"));
    rig.go("scroll");
    let view = rig.view();
    assert_eq!(view["readOnly"], true);
    assert_eq!(view["note"], en().text("set-note.newer"));
    assert_eq!(rig.row("slow")["readOnly"], true);
    assert!(!rig.act(acts::STEP, "scroll", "slow", 1), "edge 4");
    rig.pass(super::quiet());
    rig.rig.hub.settings_close();
    assert!(rig.sent().is_empty());
    rig.go("look");
    assert_eq!(rig.view()["note"], en().text("set-note.applies"));
}

#[test]
fn a_value_no_choice_matches_shows_custom_and_is_kept() {
    let rig = SetRig::new();
    rig.desk
        .set(id("clipboard"), "join_rule", Value::String("~~~".into()));
    let row = rig.find("join_rule");
    assert_eq!(row["custom"], true, "edge 3");
    assert_eq!(row["value"], en().text("set-control.custom"));
    assert!(
        row["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["on"] == false)
    );
    assert!(rig.act(acts::STEP, "clipboard", "join_breaks", 1));
    rig.rig.hub.settings_close();
    let sent = rig.sent();
    assert_eq!(sent.len(), 1);
    let kx_ui::Request::SetValues { values, .. } = &sent[0] else {
        panic!("{sent:?}")
    };
    assert!(
        !values.contains_key("join_rule"),
        "Custom is never written back"
    );
}

#[test]
fn marks_and_words_have_their_own_names() {
    let rig = SetRig::new();
    let t = en();
    let names = |row: &Json| -> Vec<(String, String)> {
        let choices = row["choices"].as_array().unwrap();
        let pair = |c: &Json| {
            (
                c["id"].as_str().unwrap().into(),
                c["label"].as_str().unwrap().into(),
            )
        };
        choices.iter().map(pair).collect()
    };
    let rule = names(&rig.find("join_rule"));
    let want = [
        ("none", "None"),
        ("dashes", "Dashes (---)"),
        ("stars", "Stars (* * *)"),
    ];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(i, l)| ((*i).into(), (*l).into()))
        .collect();
    assert_eq!(rule, want);
    let mode = names(&rig.find("mode"));
    let auto = ("auto".into(), t.set_choice(Section::Look, "mode", "auto"));
    assert!(mode.contains(&auto), "a word names its own text");
    let join = names(&rig.find("history_join"));
    assert_eq!(join[0], ("space".into(), "A space".into()));
    assert_eq!(join[1].0, "none");
}

#[test]
fn a_named_mark_shows_the_page_files_own_value() {
    let mut owners = real();
    let rows = |o: &OwnerSection| o.page.as_ref().map(|p| p.rows.clone()).unwrap_or_default();
    let clip = owners
        .iter_mut()
        .find(|o| rows(o).iter().any(|r| r.key == "join_rule"));
    let clip = clip.unwrap();
    let mut page = Page::clone(clip.page.as_ref().unwrap());
    let rule = page.rows.iter_mut().find(|r| r.key == "join_rule").unwrap();
    let Control::Choice(Choices::Listed(marks)) = &mut rule.control else {
        panic!("join_rule lists its marks")
    };
    marks[1] = Value::String("~~~".into());
    clip.page = Some(Arc::new(page));
    let rule = sane(&owners);
    let rig = SetRig::over(owners, rule);
    let shown = rig.find("join_rule")["choices"][1].clone();
    assert_eq!(shown["id"], "dashes", "the page names it");
    assert_eq!(
        shown["label"], "Dashes (~~~)",
        "the mark is the page's value"
    );
}

#[test]
fn themes_come_from_kx_theme_and_sites_show_the_value_alone() {
    let rig = SetRig::new();
    let theme = rig.find("theme");
    let ids: Vec<&str> = theme["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    let shipped = kx_theme::Themes::shipped().unwrap();
    let want: Vec<&str> = shipped.list.iter().map(|t| t.look.id.as_str()).collect();
    assert_eq!(ids, want);
    assert!(
        theme["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["label"].as_str().unwrap().is_empty())
    );
    assert_eq!(theme["custom"], false);
    let site = rig.find("translate_site");
    assert_eq!(
        site["choices"].as_array().unwrap().len(),
        1,
        "the seam: the value alone"
    );
    assert_eq!(site["custom"], false);
}
