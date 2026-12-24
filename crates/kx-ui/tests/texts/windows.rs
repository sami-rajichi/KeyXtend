//! Our windows as the guard finds them: each title names one kind of window in every language, every window file but
//! Settings asks Qt to start on top with no taskbar button, and Settings is a normal window that takes the focus
//! (ADR-0064).

use crate::{all, qml_files};
use kx_ui::i18n::keys::{
    SET_CLOSE, SET_GRIP, SET_HEADER, SET_MINIMISE, SNIP_WINDOWS, TRAY_SETTINGS, TRAY_WINDOWS,
    WINDOW_SETTINGS, WINDOWS,
};
use std::collections::BTreeMap;

/// Every window title the UI names, from the lists the hub keeps them in: ours, the tray's, Snip's and Settings'.
pub fn titles() -> impl Iterator<Item = &'static str> {
    let ours = WINDOWS.into_iter().chain(TRAY_WINDOWS);
    ours.chain(SNIP_WINDOWS).chain([WINDOW_SETTINGS])
}
/// What may come before a file's root type: comments, pragmas and imports.
const HEAD: [&str; 3] = ["//", "pragma ", "import "];
/// A root type that makes a window.
const WINDOW_ROOT: &str = "Window {";
/// What starts a window's flags.
const FLAGS: &str = "flags:";
/// The flag the guard needs there (kx-platform-windows `window`).
const ON_TOP: &str = "Qt.WindowStaysOnTopHint";
/// What the window types with no taskbar button start with: `Qt.Tool` and `Qt.ToolTip`.
const NO_BUTTON: &str = "Qt.Tool";
/// What Snip's windows add to their flags, and where it says they stay on top until the system's dialog shows.
const SNIPS: &str = "snips.over";
const SNIP_APP: &str = "SnipApp.qml";
const OVER: &str = "readonly property int over: (low ? 0 : Qt.WindowStaysOnTopHint)";
/// A window file the check must find, so a broken root reader cannot pass it.
const KEYBOARD: &str = "KbWindow.qml";
/// The one window of ours that takes the focus: a normal window, never on top, owned by none.
const SETTINGS: &str = "SettingsWindow.qml";
/// Flags the Settings window never has: on top, refusing the focus, or a tool window out of the taskbar.
const NEVER: [&str; 3] = [ON_TOP, "Qt.WindowDoesNotAcceptFocus", "Qt.Tool"];
/// What leaves a window owned by none, so the keyboard's moves never carry it.
const UNOWNED: &str = "transientParent: null";

/// The root type's line of `qml`: its first line that is not blank or a head line.
pub fn root(qml: &str) -> Option<&str> {
    let head = |l: &str| l.is_empty() || HEAD.iter().any(|h| l.starts_with(h));
    qml.lines().map(str::trim).find(|l| !head(l))
}

/// The flags line of `qml`, if any.
fn flags(qml: &str) -> Option<&str> {
    qml.lines().map(str::trim).find(|l| l.starts_with(FLAGS))
}

/// The tray menu speaks the system's language and the other windows the keyboard's, so titles differ across languages
/// too; a tip's title names both tips.
#[test]
fn each_window_title_names_one_kind_of_window_in_every_language() {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for t in all() {
        for key in titles() {
            let was = seen.insert(t.text(key), key);
            let tag = t.lang().tag;
            assert!(
                was.is_none_or(|k| k == key),
                "{tag}: {key} reads as {was:?}"
            );
        }
    }
}

/// The guard keeps a window topmost only when it starts so; Settings, which it spares, has its own rule below.
#[test]
fn every_window_file_but_settings_starts_on_top_with_no_taskbar_button() {
    let mut found = Vec::new();
    let files = qml_files();
    let snips = files.iter().find(|(n, _)| n == SNIP_APP);
    assert!(snips.is_some_and(|(_, t)| t.contains(OVER)), "{SNIP_APP}");
    for (name, text) in files {
        if root(&text) != Some(WINDOW_ROOT) || name == SETTINGS {
            continue;
        }
        let on_top = flags(&text).is_some_and(|l| l.contains(ON_TOP) || l.contains(SNIPS));
        assert!(on_top, "{name} starts on top");
        let tool = flags(&text).is_some_and(|l| l.contains(NO_BUTTON));
        assert!(tool, "{name} has no taskbar button");
        found.push(name);
    }
    assert!(found.iter().any(|n| n == KEYBOARD), "found {found:?}");
}

/// Settings is a normal window in the taskbar that takes the focus, never on top and owned by none (edge 6).
#[test]
fn the_settings_window_is_a_normal_window_that_takes_the_focus() {
    let files = qml_files();
    let text = files.iter().find(|(n, _)| n == SETTINGS).map(|(_, t)| t);
    let text = text.expect("the Settings window file");
    assert_eq!(root(text), Some(WINDOW_ROOT));
    let flags = flags(text).expect("its flags");
    let wrong: Vec<&str> = NEVER.into_iter().filter(|f| flags.contains(f)).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(text.lines().any(|l| l.trim() == UNOWNED), "owned by none");
}

/// The window's title, its header's words and the tray's Settings row, in every language.
#[test]
fn the_settings_window_and_its_tray_row_are_named_in_every_language() {
    let keys = [
        WINDOW_SETTINGS,
        TRAY_SETTINGS,
        SET_HEADER,
        SET_MINIMISE,
        SET_CLOSE,
        SET_GRIP,
    ];
    for t in all() {
        let missing: Vec<&str> = keys.into_iter().filter(|k| !t.has(k)).collect();
        assert!(missing.is_empty(), "{}: {missing:?}", t.lang().tag);
    }
}

/// Linux's desktops name each program by its file in `packaging/linux`: the app's by its name, and Settings' by its
/// window's title in each language.
#[test]
fn the_desktop_files_name_the_app_and_settings_as_the_windows_do() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/linux/");
    let read = |file: &str| std::fs::read_to_string(format!("{folder}{file}")).expect(file);
    let (app, settings) = (read("keyxtend.desktop"), read("keyxtend-settings.desktop"));
    let holds = |text: &str, line: &str| text.lines().any(|l| l == line);
    assert!(holds(&app, "Name=KeyXtend") && holds(&app, "Exec=keyxtend"));
    assert!(holds(&settings, "Exec=keyxtend --settings"));
    // Either may start a second copy, which hands over and ends with no window: a busy cursor would wait for nothing.
    for text in [&app, &settings] {
        assert!(holds(text, "StartupNotify=false"));
    }
    for t in all() {
        let tag = t.lang().tag;
        let key = if tag == "en" {
            "Name".to_owned()
        } else {
            format!("Name[{tag}]")
        };
        let line = format!("{key}={}", t.text(WINDOW_SETTINGS));
        assert!(holds(&settings, &line), "{line}");
    }
}
