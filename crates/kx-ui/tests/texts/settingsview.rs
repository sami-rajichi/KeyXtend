//! The Settings window's views the Qt Quick tests draw (`qmltest/fixtures/settings.js`), as the hub writes them over
//! every owner's real page and defaults: the first section in each language with the window's title, every page of
//! every section, the cases the row parts show (a tie, the ends, a row not live, a newer section, Custom, and About's
//! own in `settingsabout.rs`), and every click kind QML sends to `Settings.act`, by the name QML holds each under. The theme
//! cards' pictures go in their own fixture as the hub hands them over, so a part a picture reads that the hub leaves out
//! fails there too (review M6).

use crate::about::RELEASED;
use crate::pages::owners;
use crate::qml::{HEAD, LANGS, fixture, hub, var};
use crate::rule::{Rule, sane, scroll};
use crate::settingsabout::{about_pages, cases as about_cases, of_version};
use kx_module_api::page::Section;
use kx_module_api::ports::{Feature, OwnerSection, SectionState, SettingsDesk};
use kx_module_api::{ModuleId, SettingsError};
use kx_ui::Hub;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts as acts;
use serde_json::{Value, json};
use std::sync::Arc;
use toml::Table;

/// The fixture's file name.
pub const FILE: &str = "settings.js";
/// The pictures fixture's file name.
pub const LOOKS: &str = "settingslooks.js";
/// The hub's click kinds, each a `pub const` text there.
const ACTS: &str = include_str!("../../src/hub/settings/acts.rs");
/// The words the desk refuses a change with.
const REFUSED: &str = "refused by the fixture's rule";

/// Every owner's page with the values a case sets, checked by the tests' rule; no feature to switch.
pub struct Desk {
    pub owners: Vec<OwnerSection>,
    pub rule: Rule,
}

impl SettingsDesk for Desk {
    fn sections(&self) -> Vec<OwnerSection> {
        self.owners.clone()
    }

    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError> {
        let found = self.owners.iter().find(|o| o.owner == owner);
        let mut values = found
            .ok_or_else(|| SettingsError::Invalid(REFUSED.into()))?
            .values
            .clone();
        values.extend(changes.clone());
        let ok = (self.rule)(owner, &values);
        ok.then_some(())
            .ok_or_else(|| SettingsError::Invalid(REFUSED.into()))
    }

    fn features(&self) -> Vec<Feature> {
        Vec::new()
    }
}

/// A case: its name, the section and whether its Advanced page shows, a row its page shows, the owner it changes, the
/// values it sets as TOML, and whether that owner's section is newer.
pub struct Case {
    name: &'static str,
    at: (Section, bool),
    key: &'static str,
    owner: &'static str,
    set: &'static str,
    newer: bool,
}

/// The cases the row parts show: a tie dims a step, each end dims one, a switch off leaves its rows not live, a newer
/// section reads only, also beside its pager, and a value no choice matches shows Custom, between chevrons and on
/// segments.
const CASES: [Case; 7] = [
    Case {
        name: "tie",
        at: (Section::Scroll, false),
        key: "slow",
        owner: "scroll",
        set: "slow = 9\nfast = 10",
        newer: false,
    },
    Case {
        name: "ends",
        at: (Section::Scroll, false),
        key: "slow",
        owner: "scroll",
        set: "slow = 1\nfast = 40",
        newer: false,
    },
    Case {
        name: "off",
        at: (Section::Predict, false),
        key: "learn",
        owner: "predict",
        set: "on = false",
        newer: false,
    },
    Case {
        name: "newer",
        at: (Section::Scroll, false),
        key: "slow",
        owner: "scroll",
        set: "",
        newer: true,
    },
    Case {
        name: "newer_paged",
        at: (Section::Sounds, false),
        key: "sound_volume",
        owner: "ui",
        set: "",
        newer: true,
    },
    Case {
        name: "custom",
        at: (Section::Voice, true),
        key: "history_join",
        owner: "voice",
        set: "history_join = \"|\"",
        newer: false,
    },
    Case {
        name: "segments",
        at: (Section::System, true),
        key: "log_level",
        owner: "kernel",
        set: "log_level = \"loud\"",
        newer: false,
    },
];

/// The desk over every owner's real page, `case` laid over it; ids are leaked, as the kernel's are static.
pub fn desk(case: Option<&Case>) -> Arc<Desk> {
    let section = |o: crate::pages::Owner| OwnerSection {
        owner: if o.id == kx_ui::ID.as_str() {
            kx_ui::ID
        } else {
            ModuleId::new(Box::leak(o.id.into_boxed_str()))
        },
        page: Some(Arc::new(o.page)),
        values: o.defaults.clone(),
        defaults: o.defaults,
        state: SectionState::Editable,
        offers: Arc::new(o.offers),
    };
    let mut all: Vec<OwnerSection> = owners().into_iter().map(section).collect();
    if let Some(c) = case {
        let o = all.iter_mut().find(|o| o.owner.as_str() == c.owner);
        let o = o.expect("the case's owner");
        let set: Table = toml::from_str(c.set).expect("the case's values");
        o.values.extend(set);
        if c.newer {
            o.state = SectionState::Newer;
        }
    }
    let rule = scroll(sane(&all));
    Arc::new(Desk { owners: all, rule })
}

/// Each click kind by the name QML holds it under.
fn kinds() -> Value {
    json!({
        "section": acts::SECTION, "advanced": acts::ADVANCED, "back": acts::BACK, "page": acts::PAGE,
        "open": acts::OPEN, "step": acts::STEP, "flip": acts::FLIP, "pick": acts::PICK, "tick": acts::TICK,
        "toggle": acts::TOGGLE, "press": acts::PRESS, "feature": acts::FEATURE, "retry": acts::RETRY,
        "tile": acts::TILE, "clear": acts::CLEAR, "save": acts::SAVE, "part": acts::PART, "add": acts::ADD,
        "app": acts::APP, "remove": acts::REMOVE, "type": acts::TYPE, "lang": acts::LANG,
    })
}

/// Every click kind the hub takes has a name in `kinds()`, so a QML test can send each one.
#[test]
fn every_settings_click_kind_has_a_name_for_qml() {
    let named = kinds();
    let named: Vec<&Value> = named.as_object().expect("names").values().collect();
    let all = ACTS.lines().filter_map(|l| {
        let (_, text) = l.strip_prefix("pub const ")?.split_once(": &str = \"")?;
        text.strip_suffix("\";")
    });
    let all: Vec<&str> = all.collect();
    let missing: Vec<&&str> = all
        .iter()
        .filter(|k| !named.iter().any(|v| v == *k))
        .collect();
    assert!(!all.is_empty() && missing.is_empty(), "{missing:?}");
}

/// Every owner on its defaults, checked by the tests' rule; no feature to switch.
pub fn defaults() -> Arc<dyn SettingsDesk> {
    desk(None)
}

/// A released copy's hub in language `tag` with the Settings window open over `desk`.
pub fn opened(tag: &str, desk: Arc<dyn SettingsDesk>) -> Arc<Hub> {
    of_version(RELEASED, tag, desk, |_| Ok(()))
}

/// A hub in language `tag` with the Settings window open over every owner's defaults.
pub fn plain(tag: &str) -> Arc<Hub> {
    opened(tag, desk(None))
}

/// As `plain`, with `owner`'s section saved by a newer version.
pub fn newer(tag: &str, owner: &'static str) -> Arc<Hub> {
    let case = Case {
        name: "newer",
        at: (Section::ALL[0], false),
        key: "",
        owner,
        set: "",
        newer: true,
    };
    opened(tag, desk(Some(&case)))
}

/// The view now.
pub fn view(hub: &Hub) -> Value {
    serde_json::from_str(&hub.settings_view()).expect("the view is JSON")
}

/// The window's title, its header's names and the open window's view in language `tag`.
fn shown(tag: &str) -> Value {
    let hub = opened(tag, desk(None));
    let head: Value = serde_json::from_str(&hub.settings_head()).expect("the head is JSON");
    json!({ "title": hub.settings_title(), "head": head, "view": view(&hub) })
}

/// Every page of every section in language `tag`: its main pages, then its Advanced pages; the About page is the last.
fn every(tag: &str) -> Vec<Value> {
    let (hub, mut out) = (opened(tag, desk(None)), Vec::new());
    for section in Section::ALL {
        assert!(hub.settings_act(acts::SECTION, "", &spelled(section), 0));
        for advanced in [false, true] {
            if advanced && !hub.settings_act(acts::ADVANCED, "", "", 0) {
                continue;
            }
            out.push(view(&hub));
            while hub.settings_act(acts::PAGE, "", "", 1) {
                out.push(view(&hub));
            }
        }
    }
    out.extend(about_pages(&hub));
    out
}

/// `case`'s view in language `tag`: the page of its section that shows its row.
fn case_view(tag: &str, case: &Case) -> Value {
    let hub = opened(tag, desk(Some(case)));
    let (section, advanced) = case.at;
    assert!(hub.settings_act(acts::SECTION, "", &spelled(section), 0));
    assert!(!advanced || hub.settings_act(acts::ADVANCED, "", "", 0));
    let shows = |v: &Value| {
        v["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|r| r["key"] == case.key)
    };
    while !shows(&view(&hub)) {
        assert!(
            hub.settings_act(acts::PAGE, "", "", 1),
            "{}: no page shows {}",
            case.name,
            case.key
        );
    }
    view(&hub)
}

#[test]
fn the_settings_fixture_matches_the_hub() {
    let per = |f: &dyn Fn(&str) -> Value| -> Value {
        Value::Object(LANGS.iter().map(|t| ((*t).to_owned(), f(t))).collect())
    };
    let named = |tag: &str| -> Value {
        let all = CASES.iter().map(|c| (c.name.to_owned(), case_view(tag, c)));
        Value::Object(all.chain(about_cases(tag)).collect())
    };
    let text = format!(
        "{HEAD}{}{}{}{}",
        var("acts", &kinds(), true),
        var("shown", &per(&shown), true),
        var("pages", &per(&|t| Value::Array(every(t))), false),
        var("cases", &per(&named), false)
    );
    fixture(FILE.to_owned(), &text);
}

#[test]
fn the_settings_looks_fixture_matches_the_hub() {
    let (hub, _host) = hub("en");
    let looks: Value = serde_json::from_str(&hub.settings_looks()).expect("the pictures are JSON");
    let text = format!("{HEAD}{}", var("looks", &looks, false));
    fixture(LOOKS.to_owned(), &text);
}
