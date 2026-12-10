//! A question that asks with its asker's languages: the first ones of the user's order, each named in
//! itself, stand in for Yes beside Later; a pick answers Yes with its code, and a code the asker does not offer, or a
//! pick on a plain question, closes nothing.

use crate::settings::{SetRig, id};
use kx_module_api::{Bus, Notice, NoticeAnswered, NoticeAsk, keys};
use kx_test_support::host::FakeCore;
use kx_ui::Request;
use std::sync::{Arc, Mutex};

/// The selection helper's first Translate question.
fn langs_asked() -> Notice {
    Notice {
        ask: Some(&NoticeAsk::LANGS_LATER),
        ..Notice::about(keys::TRANSLATE_ASK, id("selection"))
    }
}

/// How many languages a question offers, from the theme.
fn room() -> usize {
    usize::from(kx_theme::Themes::shipped().unwrap().shape.notice.picks)
}

/// The window's rig with the keyboard's layouts in `layouts`, and the answers its hub sends on a bus.
fn rig(
    layouts: &[&str],
) -> (
    SetRig,
    Arc<Mutex<Vec<NoticeAnswered>>>,
    Vec<kx_module_api::Subscription>,
) {
    let rig = SetRig::new();
    rig.face.set_langs(layouts);
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let heard = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&heard);
    let mut subs = vec![
        bus.subscribe(move |a: &NoticeAnswered| keep.lock().unwrap().push(a.clone()))
            .unwrap(),
    ];
    subs.extend(rig.rig.hub.listen(&bus).unwrap());
    (rig, heard, subs)
}

#[test]
fn the_languages_question_offers_the_first_of_the_users_order_each_in_its_own_name() {
    let (rig, _heard, _subs) = rig(&["tr", "en"]);
    rig.rig.hub.notice(langs_asked());
    let shown = rig.rig.hub.take_notices();
    let ask = shown[0].ask.as_ref().unwrap();
    assert_eq!(ask.no, "Later");
    let picks: Vec<(&str, &str)> = ask
        .picks
        .iter()
        .map(|p| (p.value.as_str(), p.name.as_str()))
        .collect();
    let order = [
        ("en", "English"),
        ("fr", "Français"),
        ("ar", "العربية"),
        ("tr", "Türkçe"),
        ("de", "Deutsch"),
    ];
    assert_eq!(picks.len(), room(), "the theme's room");
    let first: Vec<_> = order.into_iter().take(room()).collect();
    assert_eq!(picks[..first.len()], first, "the user's order");
    assert_eq!(
        rig.rig.hub.shown_notices()[0].ask,
        shown[0].ask,
        "told again alike"
    );
}

#[test]
fn a_pick_answers_yes_with_its_code_and_closes_the_question_once() {
    let (rig, heard, _subs) = rig(&["en"]);
    rig.rig.hub.notice(langs_asked());
    let id = rig.rig.hub.take_notices()[0].id;
    assert!(!rig.rig.hub.pick(id, "xx"), "not the asker's");
    assert!(!rig.rig.hub.pick(u64::MAX, "fr"), "never shown");
    assert!(rig.rig.hub.pick(id, "ar"));
    assert_eq!(
        *heard.lock().unwrap(),
        [NoticeAnswered::picked(langs_asked(), "ar")]
    );
    let request = Request::Answered {
        notice: langs_asked(),
        yes: true,
    };
    assert_eq!(rig.sent(), [request]);
    assert!(!rig.rig.hub.pick(id, "ar"), "closed already");
    assert!(rig.rig.hub.shown_notices().is_empty());
}

#[test]
fn a_plain_question_offers_no_language_and_takes_no_pick() {
    let (rig, heard, _subs) = rig(&["en"]);
    let plain = Notice {
        ask: Some(&NoticeAsk::YES_LATER),
        ..langs_asked()
    };
    rig.rig.hub.notice(plain.clone());
    let shown = rig.rig.hub.take_notices();
    assert!(shown[0].ask.as_ref().unwrap().picks.is_empty());
    assert!(!rig.rig.hub.pick(shown[0].id, "fr"));
    assert!(
        rig.rig.hub.answer(shown[0].id, false),
        "Later still answers"
    );
    assert_eq!(*heard.lock().unwrap(), [NoticeAnswered::said(plain, false)]);
}

#[test]
fn a_shown_pick_still_answers_after_the_layouts_change() {
    let (rig, heard, _subs) = rig(&["tr"]);
    rig.rig.hub.notice(langs_asked());
    let shown = rig.rig.hub.take_notices();
    let picks = &shown[0].ask.as_ref().unwrap().picks;
    assert!(picks.iter().any(|p| p.value == "tr"), "the layout's shows");
    rig.face.set_langs(&["de"]);
    assert!(
        rig.rig.hub.pick(shown[0].id, "tr"),
        "as the question shows it"
    );
    let picked = NoticeAnswered::picked(langs_asked(), "tr");
    assert_eq!(*heard.lock().unwrap(), [picked]);
}

#[test]
fn a_plain_question_reads_no_desk() {
    let (rig, _heard, _subs) = rig(&["en"]);
    let before = rig.desk.reads();
    let plain = Notice {
        ask: Some(&NoticeAsk::YES_LATER),
        ..langs_asked()
    };
    rig.rig.hub.notice(plain);
    let id = rig.rig.hub.take_notices()[0].id;
    assert_eq!(rig.rig.hub.shown_notices().len(), 1);
    assert!(!rig.rig.hub.pick(id, "fr"));
    assert_eq!(rig.desk.reads(), before, "no list read");
}
