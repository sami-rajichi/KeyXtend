//! Translate into's views and its first question the Qt Quick tests draw (`qmltest/fixtures/settingstranslate.js`), as
//! the hub writes them in each language: the page with none chosen, with Arabic chosen, and every page; the question
//! offering the first languages of the user's order beside Later; and every listed language named in every language,
//! and no other.

use crate::files::keys_of;
use crate::pages::{Owner, owners};
use crate::qml::{HEAD, LANGS, fixture, var};
use crate::settingsview::{defaults, opened, view};
use kx_module_api::page::{ChoiceSource, Control, SubPage};
use kx_module_api::{ModuleId, Notice, NoticeArg, NoticeAsk, args, keys};
use kx_ui::i18n::keys::{TARGET, TARGET_IN};
use kx_ui::i18n::spelled;
use kx_ui::{Hub, settings_acts as acts};
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// The fixture's file name.
pub const FILE: &str = "settingstranslate.js";
/// The language the chosen view picks.
const PICK: &str = "ar";

/// The owner of the row that opens Translate into, with that row's key and section.
fn opener() -> (Owner, String, String) {
    let opens = |o: Owner| {
        let row = o
            .page
            .rows
            .iter()
            .find(|r| r.control == Control::Opens(SubPage::Translate))?;
        let (key, section) = (row.key.clone(), spelled(row.section));
        Some((o, key, section))
    };
    owners()
        .into_iter()
        .find_map(opens)
        .expect("a row opens Translate into")
}

/// Clicks `kind` with `owner`, `key` and `arg`, which must act.
fn click(hub: &Arc<Hub>, kind: &str, owner: &str, key: &str, arg: i32) {
    assert!(hub.settings_act(kind, owner, key, arg), "{kind} {key}");
}

/// The page in language `tag`: none chosen, then every page, then the first page with `PICK` chosen.
fn views(tag: &str) -> Value {
    let hub = opened(tag, defaults());
    let (owner, key, section) = opener();
    click(&hub, acts::SECTION, "", &section, 0);
    click(&hub, acts::OPEN, &owner.id, &key, 0);
    let none = view(&hub);
    let mut pages = vec![none.clone()];
    while hub.settings_act(acts::PAGE, "", "", 1) {
        pages.push(view(&hub));
    }
    while hub.settings_act(acts::PAGE, "", "", -1) {}
    click(&hub, acts::LANG, "", PICK, 0);
    json!({ "none": none, "chosen": view(&hub), "pages": pages })
}

/// The first Translate's question in language `tag`, as the banner takes it.
fn ask(tag: &str) -> Value {
    let hub = opened(tag, defaults());
    let (owner, ..) = opener();
    let site = owner.offers.get(ChoiceSource::Sites)[0].name.clone();
    let id = ModuleId::new(Box::leak(owner.id.into_boxed_str()));
    let mut notice = Notice {
        ask: Some(&NoticeAsk::LANGS_LATER),
        ..Notice::about(keys::TRANSLATE_ASK, id)
    };
    notice.args.push((args::SITE, NoticeArg::Text(site)));
    hub.notice(notice);
    let shown = hub.take_notices();
    serde_json::to_value(&shown[0]).expect("the notice is JSON")
}

#[test]
fn the_settings_translate_fixture_matches_the_hub() {
    let per = |f: &dyn Fn(&str) -> Value| -> Value {
        Value::Object(
            LANGS
                .iter()
                .map(|t| ((*t).to_owned(), f(t)))
                .collect::<Map<_, _>>(),
        )
    };
    let text = format!(
        "{HEAD}{}{}",
        var("views", &per(&views), false),
        var("asks", &per(&ask), true)
    );
    fixture(FILE.to_owned(), &text);
}

#[test]
fn every_listed_language_is_named_in_every_language_and_in_translates_tip() {
    let (owner, ..) = opener();
    let langs = owner.offers.get(ChoiceSource::Langs);
    assert!(!langs.is_empty(), "langs.toml lists languages");
    for t in crate::all() {
        let tag = t.lang().tag;
        for o in langs {
            let name = t.target(&o.value);
            assert!(
                name.as_deref().is_some_and(|n| !n.is_empty()),
                "{tag}: {}",
                o.value
            );
            let tip = t.sel_into(&o.value).unwrap_or_default();
            assert!(
                !tip.is_empty() && tip != name.unwrap_or_default(),
                "{tag}: {}",
                o.value
            );
        }
    }
}

#[test]
fn no_language_the_list_leaves_out_keeps_a_name_or_a_tip() {
    let (owner, ..) = opener();
    let langs = owner.offers.get(ChoiceSource::Langs);
    let named = |key: String| {
        let (group, code) = key.split_once('.')?;
        [TARGET, TARGET_IN]
            .contains(&group)
            .then(|| code.to_owned())
    };
    for t in crate::all() {
        let stray: Vec<String> = (t.lang().files().flat_map(keys_of))
            .filter_map(named)
            .filter(|code| !langs.iter().any(|o| o.value == *code))
            .collect();
        assert!(stray.is_empty(), "{}: {stray:?}", t.lang().tag);
    }
}

#[test]
fn the_question_offers_the_themes_room_of_languages_each_in_its_own_name() {
    let room = usize::from(
        kx_theme::Themes::shipped()
            .expect("the themes")
            .shape
            .notice
            .picks,
    );
    let (owner, ..) = opener();
    let own: Vec<(String, String)> = owner
        .offers
        .get(ChoiceSource::Langs)
        .iter()
        .map(|o| (o.value.clone(), o.name.clone()))
        .collect();
    for tag in LANGS {
        let picks = ask(tag)["ask"]["picks"].as_array().expect("picks").clone();
        assert_eq!(picks.len(), room, "{tag}");
        for p in &picks {
            let pair = (
                p["value"].as_str().unwrap_or_default().to_owned(),
                p["name"].as_str().unwrap_or_default().to_owned(),
            );
            assert!(own.contains(&pair), "{tag}: {pair:?} by its own name");
        }
    }
}
