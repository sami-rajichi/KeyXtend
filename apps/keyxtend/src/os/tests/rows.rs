//! The settings rows a system leaves out: those its table hides, and the history shortcut's where the system has none.

use super::{ports, services};
use crate::boot::Boot;
use crate::hidden::Run;
use kx_module_api::HostOs;
use kx_module_api::page::Section;
use kx_module_api::ports::{KeyName, Shortcuts};
use kx_platform::ships::Ships;
use kx_platform::{AppDirs, PlainPlatform, absent};
use kx_platform_fake::FakeShortcuts;
use kx_test_support::tempdir::TempDir;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts::{ADVANCED, PAGE, SECTION};
use serde_json::Value as Json;
use std::sync::Arc;

/// The core with two modules more, one scroll row hidden.
const TABLE: &str = r#"
modules = ["layouts", "keyboard", "scroll", "clipboard"]
hides = ["scroll.stop_at_end"]
"#;

/// The app started on `TABLE` with the system's `shortcuts`.
fn started(user: &TempDir, shortcuts: Arc<dyn Shortcuts>) -> Boot {
    let dirs = AppDirs::of(&user.path().join("app").join("keyxtend"), user.path()).unwrap();
    let run = Run::Normal;
    let mut services = services(&run, dirs.data_dir().path(), Arc::new(absent::NoInjector));
    services.shortcuts = shortcuts;
    let ships = Ships::parse(TABLE).unwrap();
    let platform = Arc::new(PlainPlatform::new(dirs));
    let mut boot = Boot::load(
        platform,
        services,
        ports(),
        &run,
        HostOs::Linux,
        &ships,
        None,
    )
    .unwrap();
    boot.start().unwrap();
    boot
}

/// The rows Settings shows in `section`, on its main and Advanced pages.
fn rows(boot: &Boot, section: Section) -> Vec<String> {
    let act = |kind, key: &str, arg| boot.hub.settings_act(kind, "", key, arg);
    boot.hub.settings_open();
    assert!(act(SECTION, &spelled(section), 0));
    let mut keys = Vec::new();
    for advanced in [false, true] {
        if advanced && !act(ADVANCED, "", 0) {
            break;
        }
        loop {
            let view: Json = serde_json::from_str(&boot.hub.settings_view()).unwrap();
            let shown = view["rows"].as_array().unwrap().iter();
            keys.extend(shown.filter_map(|r| r["key"].as_str().map(str::to_owned)));
            if !act(PAGE, "", 1) {
                break;
            }
        }
    }
    keys
}

#[test]
fn a_row_the_table_hides_is_left_out_and_its_neighbours_stay() {
    let user = TempDir::new("os-rows").unwrap();
    let boot = started(&user, Arc::new(absent::NoShortcuts));
    let scroll = rows(&boot, Section::Scroll);
    assert!(!scroll.iter().any(|k| k == "stop_at_end"), "{scroll:?}");
    assert!(scroll.iter().any(|k| k == "stop_on_press"), "{scroll:?}");
}

#[test]
fn the_history_shortcuts_row_shows_only_where_the_system_has_the_shortcut() {
    let row = |shortcuts: Arc<dyn Shortcuts>| {
        let user = TempDir::new("os-chord").unwrap();
        let shown = rows(&started(&user, shortcuts), Section::Clipboard);
        assert!(shown.iter().any(|k| k == "keep_days"), "{shown:?}");
        shown.iter().any(|k| k == "history_key")
    };
    let with = FakeShortcuts::new();
    with.set_history_keys(Some(
        ["win", "v"]
            .iter()
            .filter_map(|k| KeyName::new(k))
            .collect(),
    ));
    assert!(row(Arc::new(with)));
    assert!(!row(Arc::new(absent::NoShortcuts)));
}
