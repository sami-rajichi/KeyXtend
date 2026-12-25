//! The language in front: a switch saves the old learner and loads the new one, the same layout told again changes
//! nothing while another layout of it ends the word, only that language is opened, a missing shipped pack is told once
//! per language and run, and with prediction off nothing opens.

use crate::rig::{Rig, blob, plant, saved};
use kx_mod_predict::email::Emails;
use kx_mod_predict::score::Learned;
use kx_mod_predict::{Flow, ON_KEY, emails_blob};
use kx_module_api::keys;
use kx_module_api::ports::{ChipKind, FieldKind, LayoutId, WordsAsk};
use toml::Value;

/// A second layout, beside the rig's first, the default id.
const OTHER_LAYOUT: LayoutId = LayoutId::new(2);

#[test]
fn a_switch_saves_the_old_learner_and_loads_the_new_one() {
    let mut rig = Rig::build(|f, _| {
        plant(f, "en", &["hello"]);
        plant(f, "fr", &["bonjour"]);
    });
    assert_eq!(rig.lang("en"), Flow::Switch);
    rig.focus(FieldKind::Text);
    rig.typed("hello ");
    let loads = rig.fakes.store.loads();
    rig.lang("fr");
    assert_eq!(
        rig.fakes.store.saves(),
        1,
        "the English learner saved at once"
    );
    let en = saved(&rig.fakes, "en").unwrap();
    assert_eq!(en.view(None).count("hello"), rig.settings.min_uses + 1);
    assert_eq!(
        rig.fakes.store.loads(),
        loads + 1,
        "the French learner loaded"
    );
    rig.typed("bon");
    assert_eq!(rig.words(), ["bonjour"]);
    rig.typed("jour ");
    assert_eq!(rig.lang("fr"), Flow::Go, "the same language stays");
    rig.stop();
    let fr = saved(&rig.fakes, "fr").unwrap();
    assert_eq!(fr.view(None).count("bonjour"), rig.settings.min_uses + 1);
}

#[test]
fn a_switch_mid_word_ends_it_unlearned() {
    let mut rig = Rig::build(|f, _| plant(f, "en", &["hello"]));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("hello");
    rig.lang("fr");
    assert_eq!(rig.fakes.store.saves(), 0, "nothing changed, nothing saved");
    rig.typed(" ");
    rig.stop();
    assert!(
        rig.fakes.store.blob(&blob("fr")).is_none(),
        "no word ended in French"
    );
}

#[test]
fn the_same_layout_told_again_mid_word_keeps_the_word_and_tells_nothing() {
    let mut rig = Rig::build(|f, _| plant(f, "en", &["hello", "elbow"]));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("hel");
    let _ = rig.take();
    // Another module's start asks for the layout, and the layouts module tells everyone again.
    assert_eq!(rig.lang("en"), Flow::Go);
    assert!(rig.take().is_empty(), "nothing changed, nothing told");
    rig.typed("l");
    assert_eq!(rig.words(), ["hello"], "the word went on");
}

#[test]
fn another_layout_of_the_same_language_mid_word_ends_it_unlearned() {
    let mut rig = Rig::build(|f, _| plant(f, "en", &["hello", "elbow"]));
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("h");
    assert_eq!(
        rig.shown(OTHER_LAYOUT, "en", "en"),
        Flow::Go,
        "the same language"
    );
    rig.typed("el");
    assert_eq!(rig.words(), ["elbow"], "a new word began");
}

#[test]
fn only_the_language_in_front_is_opened_once_per_switch() {
    let mut rig = Rig::new();
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig.typed("hello world ");
    assert_eq!(rig.fakes.packs.opens("en"), 1);
    assert_eq!(rig.fakes.packs.opens("fr"), 0);
    rig.lang("fr");
    rig.typed("bonjour ");
    assert_eq!(
        (rig.fakes.packs.opens("en"), rig.fakes.packs.opens("fr")),
        (1, 1)
    );
}

#[test]
fn a_missing_shipped_pack_is_told_once_per_language_and_an_unlisted_language_never() {
    let mut rig = Rig::build(|f, _| {
        for iso in ["en", "fr"] {
            f.packs.ship(iso);
        }
    });
    rig.lang("en");
    rig.lang("de");
    rig.lang("fr");
    rig.lang("en");
    let missing: Vec<&str> = rig.notices();
    assert_eq!(missing, [keys::WORDS_MISSING; 2]);
}

#[test]
fn with_prediction_off_no_pack_or_learner_opens_and_nothing_is_told_until_it_turns_on() {
    let mut rig = Rig::build(|f, host| {
        f.packs.ship("en");
        plant(f, "en", &["hello"]);
        host.put(ON_KEY, Value::Boolean(false));
    });
    let loads = rig.fakes.store.loads();
    rig.lang("en");
    rig.lang("fr");
    rig.lang("en");
    assert_eq!(rig.fakes.packs.opens("en"), 0);
    assert_eq!(rig.fakes.store.loads(), loads, "no learner loaded");
    assert_eq!(rig.notices(), [""; 0]);
    rig.ask(WordsAsk::Power(true));
    assert_eq!(rig.fakes.packs.opens("en"), 1);
    assert_eq!(rig.notices(), [keys::WORDS_MISSING]);
    rig.focus(FieldKind::Text);
    rig.typed("hello ");
    rig.ask(WordsAsk::Power(false));
    assert_eq!(rig.fakes.store.saves(), 1, "turning off saves the learner");
    assert_eq!(
        saved(&rig.fakes, "en").unwrap().view(None).count("hello"),
        rig.settings.min_uses + 1
    );
    rig.lang("fr");
    assert_eq!(rig.fakes.packs.opens("fr"), 0);
}

#[test]
fn with_prediction_off_the_known_emails_load_only_once_it_turns_on() {
    let bytes = Emails::new(&["alex@x.org".to_owned()], usize::MAX).to_bytes();
    let mut rig = Rig::build(|f, host| {
        f.store.plant(&emails_blob().unwrap(), bytes);
        host.put(ON_KEY, Value::Boolean(false));
    });
    rig.lang("en");
    assert_eq!(rig.fakes.store.loads(), 0, "nothing is read while off");
    rig.ask(WordsAsk::Power(true));
    rig.focus(FieldKind::Text);
    rig.typed("nour@y.com ");
    rig.lang("fr");
    rig.typed("al");
    let email = |text: &str| (text.to_owned(), ChipKind::Email);
    assert!(rig.chips().contains(&email("alex@x.org")), "loaded once on");
    rig.typed(" no");
    assert!(
        rig.chips().contains(&email("nour@y.com")),
        "a switch keeps the new one"
    );
}

#[test]
fn the_missing_notice_names_its_language_as_the_layouts_did() {
    use crate::rig::Heard;
    use kx_module_api::{NoticeArg, args};
    let mut rig = Rig::build(|f, _| f.packs.ship("ar"));
    rig.named("ar", "العربية");
    let notes: Vec<_> = rig
        .take()
        .into_iter()
        .filter_map(|h| match h {
            Heard::Notice(n) => Some(n),
            _ => None,
        })
        .collect();
    let lang = notes
        .first()
        .and_then(|n| n.args.iter().find(|a| a.0 == args::LANG));
    assert_eq!(
        lang.map(|a| a.1.clone()),
        Some(NoticeArg::Text("العربية".to_owned()))
    );
}

#[test]
fn the_actor_asks_for_the_layout_when_it_begins() {
    use crate::rig::Heard;
    let rig = Rig::new();
    assert!(rig.take().contains(&Heard::Ask));
}
