//! The Settings window's texts (P13): every row of every page file has its name and hint in each language,
//! with each listed choice, flag and section named; every text the window words fills its placeholders; no text names an
//! operating system, and values read in their units with Western digits.

use crate::files::keys_of;
use crate::pages::owners;
use crate::{all, lang};
use kx_module_api::page::{Choices, Control, Row, Section, Unit};
use kx_ui::I18n;
use kx_ui::i18n::keys::{
    SET_ABOUT_MISSED, SET_ABOUT_SAID, SET_ABOUT_UNRELEASED, SET_ABOUT_VERSION, SET_ABOVE,
    SET_ADD_N, SET_ARRANGE_TICKED, SET_BELOW, SET_CHORD_SAID, SET_ENDINGS, SET_FOLDER, SET_FULL,
    SET_HEADER, SET_LEFT_FULL, SET_LEFT_OUT, SET_MINUS, SET_NEXT, SET_PARTS_ROOM, SET_PLUS,
    SET_PREVIOUS, SET_REFUSED, SET_REMOVE_ITEM, SET_SAVE_ORDER, SET_STARTING, SET_SWITCH_REFUSED,
    SET_UNDER, SET_UNIT, SET_WAITS, SET_WAITS_OFF,
};
use kx_ui::i18n::row_key;
use std::collections::BTreeSet;
use std::path::Path;
use toml::Value;

/// What a placeholder no argument filled leaves in a text.
const UNFILLED: char = '{';
/// The folders of the Settings texts, its rows' and the languages' names, one file per language named by its tag.
const SETTINGS_DIRS: [&str; 3] = ["i18n/settings", "i18n/rows", "i18n/langs"];
/// A Fluent file's extension.
const FTL: &str = "ftl";
/// Operating systems' names, which no Settings text may say.
const SYSTEMS: [&str; 4] = ["Windows", "macOS", "Linux", "Apple"];
/// The Arabic-Indic digits, which no text may show.
const EASTERN: std::ops::RangeInclusive<char> = '\u{660}'..='\u{669}';
/// The About page's rows that name the maker or an address, which the hub fills in.
const TOLD: [&str; 2] = ["maker", "website"];
/// Counts that pick every plural form: zero, one, two, few, many, other, and a big one.
const COUNTS: [usize; 7] = [0, 1, 2, 3, 11, 100, 1250];

/// The ids a choice row's values name in its message: the page's names, else each word itself.
fn choice_ids(row: &Row) -> Vec<String> {
    let Control::Choice(Choices::Listed(choices)) = &row.control else {
        return Vec::new();
    };
    if !row.names.is_empty() {
        return row.names.clone();
    }
    let id = |v: &Value| v.as_str().expect("listed choices are texts").to_owned();
    choices.iter().map(id).collect()
}

/// Each named choice of every page: its row's section and key, its id and the value its text may quote as a mark.
fn marks() -> Vec<(Section, String, String, String)> {
    let mut found = Vec::new();
    for owner in owners() {
        for row in &owner.page.rows {
            let Control::Choice(Choices::Listed(choices)) = &row.control else {
                continue;
            };
            for (id, value) in row.names.iter().zip(choices) {
                let mark = value.as_str().expect("listed choices are texts").to_owned();
                found.push((row.section, row.key.clone(), id.clone(), mark));
            }
        }
    }
    found
}

/// The ids of the names a row holds beyond its own: its choices and its flags.
fn named(row: &Row) -> Vec<String> {
    match &row.control {
        Control::Toggles(keys) => keys.clone(),
        _ => choice_ids(row),
    }
}

/// Every key the page files name: each row's name and hint, then its choices' and flags' names.
fn row_keys() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for owner in owners() {
        for row in &owner.page.rows {
            let message = row_key(row.section, &row.key);
            keys.insert(format!("{message}.hint"));
            keys.extend(named(row).iter().map(|id| format!("{message}.{id}")));
            keys.insert(message);
        }
    }
    keys
}

/// The Settings files' keys in the language of `t`, each read by its name and loaded among its files.
fn file_keys(t: &I18n) -> BTreeSet<String> {
    let tag = t.lang().tag;
    let (mut keys, base) = (BTreeSet::new(), Path::new(env!("CARGO_MANIFEST_DIR")));
    for dir in SETTINGS_DIRS {
        let path = base.join(dir).join(format!("{tag}.{FTL}"));
        let text = std::fs::read_to_string(path).expect("the Settings file reads");
        assert!(
            t.lang().files().any(|f| f == text),
            "{tag}: {dir} is loaded"
        );
        keys.extend(keys_of(&text));
    }
    keys
}

/// Every text `t` words with an argument, through the code that words it.
fn worded(t: &I18n) -> Vec<String> {
    let row = t.set_name(Section::Scroll, "slow");
    let mut texts: Vec<String> = [
        SET_MINUS,
        SET_PLUS,
        SET_PREVIOUS,
        SET_NEXT,
        SET_ABOVE,
        SET_BELOW,
        SET_UNDER,
    ]
    .iter()
    .map(|k| t.set_about(k, &row))
    .collect();
    let m = "Keyboard layouts";
    texts.extend([t.set_waits(m), t.set_waits_off(m), t.set_starting(m)]);
    texts.extend([t.set_remove_item("gmail.com"), t.set_folder("KeyXtend")]);
    for n in COUNTS {
        texts.extend([SET_SAVE_ORDER, SET_ADD_N, SET_FULL].map(|k| t.counted(k, n)));
        texts.extend([t.set_room(n), t.set_save_order(n), t.set_ticked("Copy", n)]);
        texts.extend([t.set_endings(n, n), t.set_left_out(n, "game.exe")]);
        texts.push(t.set_left_full(n, "game.exe", t.counted(SET_FULL, n)));
        let v = Value::Integer(i64::try_from(n).expect("a small count"));
        texts.extend(Unit::ALL.iter().map(|&u| t.set_value(u, &v, false)));
    }
    let (low, high) = (Value::Float(0.3), Value::Integer(3000));
    texts.extend(Unit::ALL.map(|u| t.set_range(u, &low, &high, true)));
    let mark = |(section, key, id, mark): (Section, String, String, String)| {
        t.set_mark(section, &key, &id, &mark)
    };
    texts.extend(marks().into_iter().map(mark));
    for key in TOLD {
        let (name, hint) = t.about_row(Section::System, key, "A maker", "site.example");
        texts.extend([name, hint]);
    }
    texts.extend([false, true].map(|unreleased| t.about_version("1.2.3", unreleased)));
    texts.extend([t.about_said("1.2.3", m), t.about_missed("site.example")]);
    texts
}

#[test]
fn every_page_row_has_its_name_hint_choices_and_flags_in_every_language() {
    let keys = row_keys();
    assert!(keys.len() > Section::ALL.len(), "the page files are read");
    for t in all() {
        let missing: Vec<&String> = keys.iter().filter(|k| !t.has(k)).collect();
        assert!(missing.is_empty(), "{}: {missing:?}", t.lang().tag);
    }
}

#[test]
fn every_section_has_its_name_and_each_page_row_sits_in_one_section_once() {
    for t in all() {
        let names: BTreeSet<String> = Section::ALL.iter().map(|&s| t.set_section(s)).collect();
        assert_eq!(names.len(), Section::ALL.len(), "{}", t.lang().tag);
    }
    let rows: Vec<String> = owners()
        .iter()
        .flat_map(|o| o.page.rows.iter().map(|r| row_key(r.section, &r.key)))
        .collect();
    let once: BTreeSet<&String> = rows.iter().collect();
    assert_eq!(once.len(), rows.len(), "two owners' rows share a text");
}

/// The settings texts that take an argument, besides the units and the marks.
const TAKES: [&str; 26] = [
    SET_MINUS,
    SET_PLUS,
    SET_PREVIOUS,
    SET_NEXT,
    SET_ABOVE,
    SET_BELOW,
    SET_UNDER,
    SET_WAITS,
    SET_WAITS_OFF,
    SET_FOLDER,
    SET_SAVE_ORDER,
    SET_ADD_N,
    SET_FULL,
    SET_HEADER,
    SET_ARRANGE_TICKED,
    SET_PARTS_ROOM,
    SET_REMOVE_ITEM,
    SET_STARTING,
    SET_ENDINGS,
    SET_LEFT_OUT,
    SET_LEFT_FULL,
    SET_CHORD_SAID,
    SET_ABOUT_VERSION,
    SET_ABOUT_UNRELEASED,
    SET_ABOUT_SAID,
    SET_ABOUT_MISSED,
];

#[test]
fn every_settings_text_fills_its_placeholders() {
    let marked: BTreeSet<String> = marks()
        .into_iter()
        .map(|(section, key, id, _)| format!("{}.{id}", row_key(section, &key)))
        .collect();
    let told: BTreeSet<String> = (TOLD.iter().map(|k| row_key(Section::System, k)))
        .flat_map(|k| [format!("{k}.hint"), k])
        .collect();
    for t in all() {
        let tag = t.lang().tag;
        for key in file_keys(&t) {
            let plain = t.text(&key);
            assert!(!plain.is_empty() && plain != key, "{tag}: {key}");
            let worded = TAKES.contains(&key.as_str())
                || key.starts_with(SET_UNIT)
                || marked.contains(&key)
                || told.contains(&key);
            assert!(
                worded || !plain.contains(UNFILLED),
                "{tag}: {key} takes an argument"
            );
        }
        for text in worded(&t) {
            assert!(!text.contains(UNFILLED), "{tag}: {text}");
            assert!(!text.chars().any(|c| EASTERN.contains(&c)), "{tag}: {text}");
        }
    }
}

#[test]
fn no_settings_text_names_an_operating_system() {
    for t in all() {
        for key in file_keys(&t) {
            let text = t.text(&key);
            let named = SYSTEMS.iter().find(|s| text.contains(*s));
            assert!(named.is_none(), "{}: {key} says {named:?}", t.lang().tag);
        }
    }
}

#[test]
fn a_refused_switch_and_a_switched_off_provider_have_their_own_words() {
    for t in all() {
        let tag = t.lang().tag;
        let own = [SET_SWITCH_REFUSED, SET_WAITS_OFF];
        assert!(own.iter().all(|k| t.has(k)), "{tag}: the notes are missing");
        let refused = t.text(SET_SWITCH_REFUSED);
        assert_ne!(refused, t.text(SET_REFUSED), "{tag}: not the value's words");
        assert_ne!(
            t.set_waits_off("X"),
            t.set_waits("X"),
            "{tag}: it says to switch it on"
        );
    }
}

#[test]
fn values_read_in_their_units_with_each_languages_marks() {
    let cases = [
        ("en", Unit::MsAsSeconds, Value::Integer(800), "0.8 s"),
        ("fr", Unit::MsAsSeconds, Value::Integer(800), "0,8 s"),
        ("ar", Unit::MsAsSeconds, Value::Integer(800), "0,8 ثانية"),
        ("en", Unit::FactorAsPercent, Value::Float(1.25), "125%"),
        (
            "fr",
            Unit::FactorAsPercent,
            Value::Float(1.25),
            "125\u{a0}%",
        ),
        ("en", Unit::SecondsOrMinutes, Value::Integer(120), "2 min"),
        ("ar", Unit::SecondsOrMinutes, Value::Integer(120), "دقيقتان"),
        ("en", Unit::Mb, Value::Integer(2048), "2 GB"),
        ("fr", Unit::Mb, Value::Integer(512), "512 Mo"),
        ("ar", Unit::Days, Value::Integer(14), "14 يومًا"),
        ("en", Unit::Count, Value::Integer(5000), "5,000"),
    ];
    for (tag, unit, value, want) in cases {
        assert_eq!(
            lang(tag).set_value(unit, &value, false),
            want,
            "{tag} {unit:?}"
        );
    }
    assert_eq!(
        lang("en").set_value(Unit::SecondsOrMinutes, &Value::Integer(0), true),
        "Never"
    );
}

#[test]
fn a_range_shows_its_low_end_bare_when_both_ends_read_in_one_unit() {
    let en = lang("en");
    let (low, high) = (Value::Integer(300), Value::Integer(3000));
    assert_eq!(
        en.set_range(Unit::MsAsSeconds, &low, &high, false),
        "0.3 – 3 s"
    );
    let (low, high) = (Value::Integer(64), Value::Integer(16_384));
    assert_eq!(en.set_range(Unit::Mb, &low, &high, false), "64 MB – 16 GB");
    let (low, high) = (Value::Integer(0), Value::Integer(1800));
    let never = en.set_range(Unit::SecondsOrMinutes, &low, &high, true);
    assert_eq!(never, "Never – 30 min");
}

#[test]
fn every_listed_choice_that_is_no_word_is_named_by_its_page() {
    let word =
        |id: &str| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    for owner in owners() {
        for row in &owner.page.rows {
            let ids = choice_ids(row);
            let bad: Vec<&String> = ids.iter().filter(|id| !word(id)).collect();
            assert!(bad.is_empty(), "{}: {} names {bad:?}", owner.id, row.key);
            assert!(
                !ids.iter().any(|id| id == "hint"),
                "a choice would hide its row's hint"
            );
        }
    }
    assert!(!marks().is_empty(), "the marks are named in the pages");
}
