//! The new-version look over the whole app (ADR-0111): the banner asks at the start and nothing is read before its Yes,
//! a newer version shows with a button that opens the download page, Settings' switch and button work it, also when one
//! follows the other at once, and a hidden run, a switched-off module and a copy that leaves it out neither ask nor
//! look.

use crate::rig::{APP, Rig, WAIT};
use keyxtend::about::VERSION;
use keyxtend::boot::Boot;
use keyxtend::drain;
use keyxtend::hidden::Run;
use kx_kernel::KERNEL;
use kx_mod_news::{ID, LOOK_KEY, Table};
use kx_module_api::HostOs;
use kx_module_api::ModuleState::Active;
use kx_module_api::ports::{AppVersion, NewsError};
use kx_platform::ships::{NEWS, Ships};
use kx_ui::i18n::keys::{SET_OFF, SET_ON};
use kx_ui::settings_acts::{FLIP, OPEN, PRESS, SECTION};
use kx_ui::{Hub, Shown, Wake};
use serde_json::Value;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use toml::Table as Toml;

/// Past any version this build can have.
const NEWER: AppVersion = AppVersion::new(9999, 0, 0);
/// The Settings section, the kernel's row in it that opens the About page, and the button's row there.
const SYSTEM: &str = "system";
const ABOUT: &str = "about";
const LOOK_NOW: &str = "look_now";

/// The app of `rig`, started, and its notice wakes.
fn started(rig: &Rig) -> (Boot, Receiver<()>) {
    let mut boot = rig.load();
    let told = notices(&boot.hub);
    boot.start().unwrap();
    (boot, told)
}

/// The notice wakes of `hub` from now on.
fn notices(hub: &Hub) -> Receiver<()> {
    let (tell, told) = channel();
    hub.set_waker(Box::new(move |w| {
        if w == Wake::Notices {
            let _ = tell.send(());
        }
    }));
    told
}

/// The next shown notice whose text holds `words`.
fn shown(hub: &Hub, told: &Receiver<()>, words: &str) -> Shown {
    loop {
        told.recv_timeout(WAIT).unwrap();
        let found = |s: &Shown| s.text.contains(words);
        if let Some(found) = hub.take_notices().into_iter().find(found) {
            return found;
        }
    }
}

/// The answer saved in the settings file of `rig`, if any.
fn saved(rig: &Rig) -> Option<String> {
    let text = std::fs::read_to_string(rig.files().settings).ok()?;
    let file: Toml = text.parse().unwrap();
    let look = file.get(ID.as_str())?.get(LOOK_KEY)?;
    look.as_str().map(str::to_owned)
}

#[test]
fn a_yes_on_the_banner_looks_once_and_its_news_opens_the_download_page() {
    let rig = Rig::new();
    rig.news.set(Ok(NEWER));
    let (boot, told) = started(&rig);
    let question = shown(&boot.hub, &told, "look for new versions");
    assert!(rig.news.asked().is_empty(), "nothing before a yes");
    assert!(boot.hub.answer(question.id, true));
    let news = shown(&boot.hub, &told, "9999.0.0");
    assert_eq!(saved(&rig).as_deref(), Some("on"));
    let table = Table::shipped().unwrap();
    let asked = rig.news.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].address, table.address);
    assert!(rig.web.opened().is_empty(), "nothing opens by itself");
    assert!(boot.hub.answer(news.id, true));
    assert!(rig.web.wait_opened(1, WAIT));
    assert_eq!(rig.web.opened(), [table.page]);
}

#[test]
fn a_question_closed_without_an_answer_comes_back_at_the_next_start() {
    let rig = Rig::new();
    let (boot, told) = started(&rig);
    let question = shown(&boot.hub, &told, "look for new versions");
    boot.hub.dismiss(question.id);
    drop(boot);
    assert_eq!(saved(&rig), None, "no answer");
    let (boot, told) = started(&rig);
    let again = shown(&boot.hub, &told, "look for new versions");
    assert!(boot.hub.answer(again.id, false));
    drop(boot);
    assert_eq!(saved(&rig).as_deref(), Some("off"));
    assert_eq!(rig.news.asked(), []);
}

/// Opens Settings on the About page, which holds the module's rows.
fn open_about(hub: &Arc<Hub>) {
    hub.settings_open();
    assert!(hub.settings_act(SECTION, "", SYSTEM, 0));
    assert!(hub.settings_act(OPEN, KERNEL.as_str(), ABOUT, 0));
}

/// Row `key` of the module on the Settings page shown, or the button on its card.
fn row(hub: &Hub, key: &str) -> Option<Value> {
    let view: Value = serde_json::from_str(&hub.settings_view()).unwrap();
    let mut shown = view["rows"].as_array().unwrap().clone();
    shown.push(view["about"]["look"].clone());
    let ours = |r: &Value| r["owner"] == ID.as_str() && r["key"] == key;
    shown.into_iter().find(ours)
}

#[test]
fn settings_shows_an_unanswered_look_as_off_and_its_button_answers_in_words() {
    let rig = Rig::new();
    let (boot, told) = started(&rig);
    let hub = &boot.hub;
    open_about(hub);
    assert!(row(hub, LOOK_NOW).is_some());
    let off = hub.i18n().text(SET_OFF);
    assert_eq!(row(hub, LOOK_KEY).unwrap()["value"], off.as_str());
    assert!(hub.settings_act(PRESS, ID.as_str(), LOOK_NOW, 0));
    let _ = shown(hub, &told, "could not read its page");
    rig.news.set(Ok(AppVersion::new(0, 0, 0)));
    assert!(hub.settings_act(PRESS, ID.as_str(), LOOK_NOW, 0));
    let _ = shown(hub, &told, "newest version");
    assert_eq!(rig.news.asked().len(), 2);
    assert!(hub.settings_act(FLIP, ID.as_str(), LOOK_KEY, 0));
    let on = hub.i18n().text(SET_ON);
    assert_eq!(row(hub, LOOK_KEY).unwrap()["value"], on.as_str());
}

/// Each flip starts the module again: the press waits for the first start and outlives the second.
#[test]
fn look_now_is_answered_though_the_switch_is_flipped_right_before_it_and_during_its_look() {
    let rig = Rig::new();
    std::fs::write(rig.files().settings, "[news]\nlook = \"off\"\n").unwrap();
    rig.news.set(Ok(AppVersion::new(0, 0, 0)));
    rig.news.hold(true);
    let (boot, told) = started(&rig);
    let Boot {
        kernel,
        hub,
        requests,
        heard,
        ..
    } = boot;
    let thread = drain::spawn(kernel, Arc::clone(&hub), requests, None, None).unwrap();
    let click = |kind, key| hub.settings_act(kind, ID.as_str(), key, 0);
    hub.settings_open();
    assert!(click(FLIP, LOOK_KEY) && click(PRESS, LOOK_NOW));
    assert!(rig.news.wait_asked(1, WAIT), "the flip's own look");
    assert!(click(FLIP, LOOK_KEY));
    hub.settings_close();
    assert!(rig.news.wait_asked(2, WAIT), "the press, looked for again");
    rig.news.hold(false);
    let _ = shown(&hub, &told, "newest version");
    assert!(drain::stop(&hub, thread));
    assert_eq!(saved(&rig).as_deref(), Some("off"));
    drop(heard);
}

/// The notices' texts `rig`'s copy shows after its start as `run`, over `ships`, and its modules' stop.
fn texts_of(rig: &Rig, run: &Run, ships: &Ships) -> (Boot, Vec<String>) {
    let mut boot = rig.load_of(run, rig.services(run), HostOs::Windows, ships);
    boot.start().unwrap();
    boot.kernel.stop_all();
    let texts = boot.hub.take_notices().into_iter().map(|n| n.text);
    let texts = texts.collect();
    (boot, texts)
}

#[test]
fn a_hidden_run_a_copy_without_the_look_and_a_switched_off_module_neither_ask_nor_look() {
    let (hidden, every) = (Run::hidden(APP.into()), Ships::every());
    let without = Ships::every().without(NEWS);
    for (run, ships, off) in [
        (&hidden, &every, false),
        (&Run::Normal, &without, false),
        (&Run::Normal, &every, true),
    ] {
        let rig = Rig::new();
        rig.news.set(Err(NewsError::Net));
        let disabled = if off { ID.as_str() } else { "" };
        let file = format!("[kernel]\ndisabled = [\"{disabled}\"]\n[{ID}]\nlook = \"ask\"\n");
        std::fs::write(rig.files().settings, file).unwrap();
        let (boot, texts) = texts_of(&rig, run, ships);
        let asked = texts.iter().any(|t| t.contains("look for new versions"));
        assert!(!asked, "{texts:?}");
        assert_eq!(rig.news.asked(), []);
        assert_ne!(boot.kernel.state(ID), Some(Active));
    }
}

/// A hidden run saves no answer and looks for nothing, so its rows would do nothing there.
#[test]
fn a_copy_without_the_look_and_a_hidden_run_show_none_of_its_rows() {
    for (run, ships) in [
        (Run::Normal, Ships::every().without(NEWS)),
        (Run::hidden(APP.into()), Ships::every()),
    ] {
        let rig = Rig::new();
        let mut boot = rig.load_of(&run, rig.services(&run), HostOs::Windows, &ships);
        boot.start().unwrap();
        open_about(&boot.hub);
        let rows = [LOOK_KEY, LOOK_NOW].map(|k| row(&boot.hub, k));
        assert_eq!(rows, [None, None]);
        let view: Value = serde_json::from_str(&boot.hub.settings_view()).unwrap();
        let version = boot.hub.i18n().about_version(VERSION, VERSION == "0.0.0");
        assert_eq!(view["about"]["said"], version, "the version alone");
    }
}
