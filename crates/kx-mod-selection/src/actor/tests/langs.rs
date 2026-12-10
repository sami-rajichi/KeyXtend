//! The first Translate with no language chosen, or a saved one the table no longer lists: it asks once, whatever
//! `translate_ok` says, with the user's languages from the module's own table; a pick saves the language and the yes
//! and opens as a Yes does; Later, a late pick, a plain Yes or a code not in the table saves nothing, and the last two
//! end the question as Later does; a chosen language keeps Yes and Later; and the strip carries the language chosen.

use std::time::Duration;

use kx_module_api::ports::{ChipsView, SelChip, SelKind};
use kx_module_api::{NoticeAnswered, NoticeArg, NoticeAsk, args, keys};
use kx_test_support::host::FakeHost;
use toml::Value;

use super::super::Msg;
use super::rig::Rig;
use super::spots::sel;
use crate::langs::langs;
use crate::settings::{SelSettings, TRANSLATE_OK_KEY, TRANSLATE_TO_KEY};

/// A rig whose user said `ok` to Translate before, with no language chosen, its Translate clicked once on a read-only
/// selection.
fn asked(ok: bool) -> Rig {
    let mut rig = Rig::build(|h| h.put(TRANSLATE_OK_KEY, Value::Boolean(ok)));
    rig.watch.set_text("bonjour");
    rig.focus(sel(SelKind::ReadOnly, 40));
    rig.act(SelChip::Translate);
    rig
}

/// The user picks language `code` on the last question.
fn pick(rig: &mut Rig, code: &str) {
    let notice = rig.question().unwrap();
    rig.send(Msg::Answered(NoticeAnswered::picked(notice, code)));
}

/// What `rig` saved: the language and the yes.
fn saved(rig: &Rig) -> (String, bool) {
    let s = rig.saved();
    (s.translate_to, s.translate_ok)
}

/// True when nothing was read or opened.
fn untouched(rig: &Rig) -> bool {
    rig.reads().is_empty() && rig.web.opened().is_empty()
}

/// The target the last strip shown carries.
fn carried(rig: &Rig) -> Option<String> {
    let mut views = rig.views().into_iter().rev();
    views
        .find_map(|v| match v {
            ChipsView::Shown { to, .. } => Some(to),
            ChipsView::Hidden => None,
        })
        .flatten()
}

#[test]
fn with_no_language_chosen_the_first_translate_asks_with_the_languages_whatever_the_yes_says() {
    for ok in [false, true] {
        let rig = asked(ok);
        let ask = rig.question().unwrap();
        assert_eq!(ask.ask, Some(&NoticeAsk::LANGS_LATER), "ok {ok}");
        let site = (args::SITE, NoticeArg::Text("Google Translate".into()));
        assert!(ask.args.contains(&site), "the site's question as today");
        assert!(untouched(&rig), "nothing read before an answer");
    }
}

#[test]
fn a_pick_saves_the_language_and_the_yes_and_opens_the_page_in_it() {
    let mut rig = asked(false);
    pick(&mut rig, "zh");
    assert_eq!(saved(&rig), ("zh".to_owned(), true));
    let link = rig.web.opened().pop().unwrap();
    assert!(link.expose().contains("tl=zh-CN&"), "the site's own code");
    assert_eq!(rig.reads().len(), 1);
    rig.focus(sel(SelKind::ReadOnly, 60));
    rig.act(SelChip::Translate);
    assert_eq!(rig.web.opened().len(), 2, "the next click opens at once");
    assert_eq!(rig.keys(), [keys::TRANSLATE_ASK]);
}

#[test]
fn later_saves_nothing_and_the_next_click_asks_with_the_languages_again() {
    let mut rig = asked(false);
    rig.reply(false);
    assert!(untouched(&rig));
    assert_eq!(saved(&rig), (String::new(), false));
    rig.act(SelChip::Translate);
    assert_eq!(rig.keys(), [keys::TRANSLATE_ASK; 2]);
    assert_eq!(rig.question().unwrap().ask, Some(&NoticeAsk::LANGS_LATER));
}

#[test]
fn a_late_pick_is_told_and_saves_nothing() {
    let mut rig = asked(false);
    let limit = SelSettings::from_defaults().unwrap().consent();
    rig.advance(limit.saturating_add(Duration::from_micros(1)));
    pick(&mut rig, "ar");
    assert!(untouched(&rig));
    assert_eq!(saved(&rig), (String::new(), false));
    assert_eq!(rig.keys(), [keys::TRANSLATE_ASK, keys::TRANSLATE_FAILED]);
}

#[test]
fn a_plain_yes_or_a_code_not_in_the_table_saves_nothing_and_ends_the_question_as_later_does() {
    for code in [None, Some("xx")] {
        let mut rig = asked(false);
        match code {
            Some(code) => pick(&mut rig, code),
            None => rig.reply(true),
        }
        pick(&mut rig, "ar");
        assert!(untouched(&rig), "{code:?}: the question is gone");
        assert_eq!(saved(&rig), (String::new(), false), "{code:?}");
        rig.act(SelChip::Translate);
        assert_eq!(
            rig.keys(),
            [keys::TRANSLATE_ASK; 2],
            "{code:?}: asked again"
        );
        let ask = rig.question().unwrap().ask;
        assert_eq!(ask, Some(&NoticeAsk::LANGS_LATER), "{code:?}");
    }
}

#[test]
fn a_saved_language_the_table_no_longer_lists_asks_with_the_languages_and_sends_nothing() {
    for code in ["he", "xx"] {
        assert!(langs().unwrap().get(code).is_none(), "{code} is not listed");
        let mut rig = Rig::build(|h: &mut FakeHost| {
            h.put(TRANSLATE_TO_KEY, Value::String(code.into()));
            h.put(TRANSLATE_OK_KEY, Value::Boolean(true));
        });
        rig.watch.set_text("bonjour");
        rig.focus(sel(SelKind::ReadOnly, 40));
        assert_eq!(carried(&rig), None, "{code}: the strip names no target");
        rig.act(SelChip::Translate);
        let ask = rig.question().unwrap().ask;
        assert_eq!(ask, Some(&NoticeAsk::LANGS_LATER), "{code}");
        assert!(untouched(&rig), "{code}: nothing read or sent");
        pick(&mut rig, "ar");
        assert_eq!(saved(&rig), ("ar".to_owned(), true), "{code}");
        let link = rig.web.opened().pop().unwrap();
        assert!(link.expose().contains("tl=ar&"), "{code}: the pick's code");
    }
}

#[test]
fn a_chosen_language_keeps_yes_and_later() {
    let mut rig =
        Rig::build(|h: &mut FakeHost| h.put(TRANSLATE_TO_KEY, Value::String("ar".into())));
    rig.watch.set_text("bonjour");
    rig.focus(sel(SelKind::ReadOnly, 40));
    rig.act(SelChip::Translate);
    assert_eq!(rig.question().unwrap().ask, Some(&NoticeAsk::YES_LATER));
}

#[test]
fn the_strip_carries_the_language_chosen_and_none_before() {
    let mut rig = asked(false);
    assert_eq!(carried(&rig), None);
    pick(&mut rig, "ar");
    rig.focus(sel(SelKind::Editable, 60));
    assert_eq!(
        carried(&rig).as_deref(),
        Some("ar"),
        "a new strip after the pick"
    );
    let mut set =
        Rig::build(|h: &mut FakeHost| h.put(TRANSLATE_TO_KEY, Value::String("fr".into())));
    set.focus(sel(SelKind::Editable, 40));
    assert_eq!(carried(&set).as_deref(), Some("fr"));
}
