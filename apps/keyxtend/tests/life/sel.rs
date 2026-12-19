//! The selection chips over the whole app: the module starts with its watch and Quit lets it go, Translate opens the
//! page in the language the user chose, never the system's, the first one asks with the languages and a pick saves
//! and opens, and switched off it watches and opens nothing.

use crate::rig::{Rig, WAIT, hear};
use keyxtend::boot::Boot;
use keyxtend::drain;
use kx_mod_selection::{TRANSLATE_OK_KEY, TRANSLATE_TO_KEY};
use kx_module_api::ModuleState::Active;
use kx_module_api::ports::{BASE_DPI, ChipAct, ChipsView, Rect, Screen, SelChip, SelKind, SelSpot};
use kx_ui::{Hub, Shown, Wake};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

/// The language the user chose in the Translate test.
const ARABIC: &str = "ar";
/// The system's display language there, which Translate no longer follows.
const FRENCH: &str = "fr-FR";
/// What the page's link holds for the chosen target, as the site table spells it.
const TO_ARABIC: &str = "tl=ar&";
/// The text the user selected.
const HELLO: &str = "hello";

/// A read-only box with a selection on one line, on the rig's one screen.
fn selected() -> SelSpot {
    let line = Rect {
        x: 100,
        y: 40,
        w: 200,
        h: 20,
    };
    let rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };
    SelSpot {
        box_id: 0,
        kind: SelKind::ReadOnly,
        selected: true,
        first: Some(line),
        last: Some(line),
        caret: None,
        screen: Screen {
            rect,
            dpi: BASE_DPI,
            primary: true,
        },
        unplaced: false,
        offset: None,
    }
}

/// The round of the next strip shown with no tick, passing over the other views.
fn shown(views: &Receiver<ChipsView>) -> u32 {
    loop {
        if let ChipsView::Shown {
            round, acted: None, ..
        } = views.recv_timeout(WAIT).unwrap()
        {
            return round;
        }
    }
}

/// The first shown question that offers a list, taking the notices at each of the hub's notice wakes.
fn question(hub: &Hub, told: &Receiver<()>) -> Shown {
    loop {
        told.recv_timeout(WAIT).unwrap();
        let listed = |s: &Shown| s.ask.as_ref().is_some_and(|a| !a.picks.is_empty());
        if let Some(found) = hub.take_notices().into_iter().find(listed) {
            return found;
        }
    }
}

#[test]
fn the_selection_module_starts_with_its_watch_and_quit_lets_it_go() {
    let rig = Rig::new();
    let mut boot = rig.load();
    boot.start().unwrap();
    assert_eq!(boot.kernel.state(kx_mod_selection::ID), Some(Active));
    assert!(rig.sel.watching(), "it watches the selection");
    let Boot {
        kernel,
        hub,
        requests,
        heard,
        ..
    } = boot;
    let thread = drain::spawn(kernel, Arc::clone(&hub), requests, None, None).unwrap();
    assert!(hub.quit());
    thread.join().unwrap();
    assert!(!rig.sel.watching(), "Quit let go");
    drop(heard);
}

#[test]
fn translate_opens_the_page_in_the_language_chosen_never_the_systems() {
    let rig = Rig::new();
    rig.look.set_language(FRENCH);
    let id = kx_mod_selection::ID;
    let section = format!("[{id}]\n{TRANSLATE_OK_KEY} = true\n{TRANSLATE_TO_KEY} = \"{ARABIC}\"\n");
    std::fs::write(rig.files().settings, section).unwrap();
    rig.sel.set_text(HELLO);
    let mut boot = rig.load();
    let bus = boot.kernel.bus();
    let (_v, views) = hear::<ChipsView>(&bus);
    boot.start().unwrap();
    rig.sel.focus(selected());
    let round = shown(&views);
    let chip = SelChip::Translate;
    bus.publish(&ChipAct { round, chip }).unwrap();
    assert!(rig.web.wait_opened(1, WAIT), "the page opened");
    let opened = rig.web.opened();
    let target = opened[0].expose().contains(TO_ARABIC);
    assert!(target, "the page asks for the language chosen");
}

#[test]
fn the_first_translate_asks_with_the_languages_and_a_pick_saves_both_and_opens_in_it() {
    let rig = Rig::new();
    rig.sel.set_text(HELLO);
    let mut boot = rig.load();
    let bus = boot.kernel.bus();
    let (_v, views) = hear::<ChipsView>(&bus);
    let (tell, told) = mpsc::channel();
    boot.hub.set_waker(Box::new(move |w| {
        if matches!(w, Wake::Notices) {
            let _ = tell.send(());
        }
    }));
    boot.start().unwrap();
    rig.sel.focus(selected());
    let round = shown(&views);
    let chip = SelChip::Translate;
    bus.publish(&ChipAct { round, chip }).unwrap();
    let asked = question(&boot.hub, &told);
    let ask = asked.ask.as_ref().unwrap();
    assert!(ask.picks.iter().any(|p| p.value == ARABIC), "{ask:?}");
    assert!(boot.hub.pick(asked.id, ARABIC));
    assert!(rig.web.wait_opened(1, WAIT), "the page opened");
    assert!(rig.web.opened()[0].expose().contains(TO_ARABIC));
    let saved = std::fs::read_to_string(rig.files().settings).unwrap();
    let saved: toml::Table = saved.parse().unwrap();
    let section = &saved[kx_mod_selection::ID.as_str()];
    assert_eq!(section[TRANSLATE_TO_KEY].as_str(), Some(ARABIC));
    assert_eq!(section[TRANSLATE_OK_KEY].as_bool(), Some(true));
}

#[test]
fn with_the_selection_module_switched_off_nothing_watches_or_opens() {
    let rig = Rig::new();
    let section = format!("[kernel]\ndisabled = [\"{}\"]\n", kx_mod_selection::ID);
    std::fs::write(rig.files().settings, section).unwrap();
    let mut boot = rig.load();
    boot.start().unwrap();
    let state = boot.kernel.state(kx_mod_selection::ID);
    assert!(
        state.is_some_and(|s| s != Active),
        "shipped, but off: {state:?}"
    );
    assert_eq!(boot.kernel.state(kx_mod_keyboard::ID), Some(Active));
    assert_eq!(rig.sel.calls().watches, 0, "no watch");
    assert!(rig.web.opened().is_empty(), "no link");
}
