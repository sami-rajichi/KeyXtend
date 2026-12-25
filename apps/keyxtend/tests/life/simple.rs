//! The simple way's note over the whole app (P14, ADR-0108): a copy that has one shows it once its modules started,
//! with its switch on Features and system's Advanced page; Don't show again saves the switch off, so the next start
//! shows none; a copy without one shows neither the note nor the switch.

use crate::fakes::{ports, tray};
use crate::rig::Rig;
use keyxtend::boot::Boot;
use keyxtend::hidden::Run;
use kx_module_api::page::Section;
use kx_module_api::{HostOs, Notice, NoticeAsk, keys};
use kx_platform::ships::Ships;
use kx_settings::peek;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts::{ADVANCED, SECTION};
use kx_ui::{SIMPLE_ROW, SimpleWay};
use serde_json::Value as Json;

/// The app over `rig`'s fakes on Windows, a normal run with every module and the `simple` way's note it may show,
/// started.
fn started(rig: &Rig, simple: Option<SimpleWay>) -> Boot {
    let run = Run::Normal;
    let (services, ui) = (rig.services(&run), ports(tray()));
    let ships = Ships::every();
    let mut boot = Boot::load(
        rig.platform(),
        services,
        ui,
        &run,
        HostOs::Windows,
        &ships,
        simple,
    )
    .unwrap();
    boot.start().unwrap();
    boot
}

/// The keys of the rows on Features and system's Advanced page.
fn advanced(boot: &Boot) -> Vec<String> {
    let act = |kind, key: &str| boot.hub.settings_act(kind, "", key, 0);
    boot.hub.settings_open();
    assert!(act(SECTION, &spelled(Section::System)));
    assert!(act(ADVANCED, ""));
    let view: Json = serde_json::from_str(&boot.hub.settings_view()).unwrap();
    let rows = view["rows"].as_array().unwrap().iter();
    rows.filter_map(|r| r["key"].as_str().map(str::to_owned))
        .collect()
}

/// The text of `key`'s note in `boot`'s keyboard language.
fn text(boot: &Boot, key: &'static str) -> String {
    let note = Notice {
        ask: Some(&NoticeAsk::GOT_IT_NO_MORE),
        ..Notice::plain(key)
    };
    boot.hub.i18n().notice(&note)
}

#[test]
fn a_copy_the_simple_way_shows_its_note_once_started_and_its_switch() {
    let ways = [
        (SimpleWay::Installed, keys::SIMPLE_INSTALLED),
        (SimpleWay::Portable, keys::SIMPLE_PORTABLE),
    ];
    for (way, key) in ways {
        let rig = Rig::new();
        let boot = started(&rig, Some(way));
        let notes = boot.hub.take_notices();
        let ours: Vec<_> = notes
            .iter()
            .filter(|n| n.text == text(&boot, key))
            .collect();
        assert_eq!(ours.len(), 1, "{way:?}: {notes:?}");
        assert!(advanced(&boot).iter().any(|k| k == SIMPLE_ROW), "{way:?}");
    }
}

#[test]
fn a_copy_without_a_note_shows_neither_the_note_nor_its_switch() {
    let rig = Rig::new();
    let boot = started(&rig, None);
    let notes = boot.hub.take_notices();
    let simple = [keys::SIMPLE_INSTALLED, keys::SIMPLE_PORTABLE].map(|k| text(&boot, k));
    assert!(!notes.iter().any(|n| simple.contains(&n.text)), "{notes:?}");
    let rows = advanced(&boot);
    assert!(!rows.iter().any(|k| k == SIMPLE_ROW), "{rows:?}");
    assert!(rows.iter().any(|k| k == "log_level"), "its neighbours stay");
}

#[test]
fn dont_show_again_is_saved_so_the_next_start_shows_no_note() {
    let rig = Rig::new();
    let boot = started(&rig, Some(SimpleWay::Portable));
    let note = boot.hub.take_notices();
    let id = note
        .iter()
        .find(|n| n.text == text(&boot, keys::SIMPLE_PORTABLE))
        .unwrap()
        .id;
    assert!(boot.hub.answer(id, false), "Don't show again");
    let saved = peek(&rig.files()).unwrap();
    assert_eq!(saved["ui"][SIMPLE_ROW].as_bool(), Some(false));
    drop(boot);
    let again = started(&rig, Some(SimpleWay::Portable));
    let shown = again.hub.take_notices();
    let simple = text(&again, keys::SIMPLE_PORTABLE);
    assert!(!shown.iter().any(|n| n.text == simple), "{shown:?}");
    assert!(
        advanced(&again).iter().any(|k| k == SIMPLE_ROW),
        "the switch brings it back"
    );
}
