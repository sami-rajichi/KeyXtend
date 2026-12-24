//! The two folders the window shows through the platform's reveal: Open my settings folder, and Parts by others with
//! the licences. One that does not open says so on its row, with its name, until the next click.

use super::SetRig;
use crate::about::{RELEASED, about};
use kx_module_api::ports::{FolderError, FolderPath, FolderReveal};
use kx_platform_fake::FakeFolderReveal;
use kx_test_support::tempdir::TempDir;
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// How long a test waits for the reveal's own thread.
const WAIT: Duration = Duration::from_secs(10);
/// The button rows that show a folder.
const ROWS: [&str; 2] = ["settings_folder", "parts"];

/// The window with both its folders at `folder`, and the reveal its `ui` module took.
fn over(folder: &Path) -> (SetRig, Arc<FakeFolderReveal>) {
    let r = SetRig::new();
    r.rig.hub.set_settings_folder(folder.to_path_buf());
    let told = about(RELEASED, folder.to_path_buf(), |_| Ok(()));
    r.rig.hub.set_about(told);
    let reveal = Arc::new(FakeFolderReveal::new());
    let shared: Arc<dyn FolderReveal> = reveal.clone();
    r.rig.hub.settings_reveal(Some(shared));
    (r, reveal)
}

/// Presses row `key`, wherever its page is.
fn press(r: &SetRig, key: &str) -> bool {
    assert_eq!(r.find(key)["note"], Json::Null, "{key}: nothing missed yet");
    r.act(acts::PRESS, "kernel", key, 0)
}

/// What a row says when `folder` did not open, in English: its last two names alone.
fn refusal(folder: &Path) -> String {
    let names: Vec<_> = folder.iter().map(|n| n.to_str().unwrap()).collect();
    let [.., above, last] = names.as_slice() else {
        panic!("a folder in another")
    };
    format!("The folder {above}{MAIN_SEPARATOR}{last} did not open.")
}

#[test]
fn each_key_shows_its_folder_while_the_module_runs_and_writes_nothing() {
    let dir = TempDir::new("kx-set-folder").unwrap();
    for key in ROWS {
        let (r, reveal) = over(dir.path());
        assert!(press(&r, key), "{key}");
        assert!(reveal.wait_shown(1, WAIT), "{key}");
        let want = FolderPath::new(dir.path().to_path_buf()).unwrap();
        assert_eq!(reveal.shown(), [want], "{key}");
        assert_eq!(r.row(key)["note"], Json::Null, "{key}");
        assert!(r.sent().is_empty(), "no write");
    }
}

/// A USB stick is no fixed drive, and a link is never followed (ADR-0046), so the system's own answer comes later.
#[test]
fn a_folder_the_system_refuses_says_so_on_its_row_until_the_next_click() {
    let dir = TempDir::new("kx-set-folder").unwrap();
    for key in ROWS {
        let (r, reveal) = over(dir.path());
        reveal.set_error(Some(FolderError::BadPath));
        assert!(press(&r, key), "{key}");
        while r.row(key)["note"].is_null() {
            r.wait();
        }
        assert_eq!(r.row(key)["note"], refusal(dir.path()), "{key}");
        let view = r.view();
        let noted = |row: &&Json| !row["note"].is_null();
        let rows = view["rows"].as_array().unwrap();
        assert_eq!(rows.iter().filter(noted).count(), 1, "its own row alone");
        r.go("system");
        assert_eq!(r.find(key)["note"], Json::Null, "{key}: the next click");
    }
}

/// Linux without its portal has no reveal, nor does a window whose module stopped.
#[test]
fn a_folder_with_nothing_to_show_it_says_so_at_once() {
    let dir = TempDir::new("kx-set-folder").unwrap();
    for key in ROWS {
        let (r, _reveal) = over(dir.path());
        r.rig.hub.settings_reveal(None);
        r.find(key);
        r.view();
        r.woken();
        assert!(!press(&r, key), "{key}");
        assert!(r.woken() > 0, "{key}: drawn again");
        assert_eq!(r.row(key)["note"], refusal(dir.path()), "{key}");
    }
}

#[test]
fn a_folder_the_window_may_not_ask_for_says_so_at_once() {
    let folder = PathBuf::from("KeyXtend").join("licenses");
    for key in ROWS {
        let (r, reveal) = over(&folder);
        assert!(!press(&r, key), "{key}");
        assert_eq!(r.row(key)["note"], refusal(&folder), "{key}");
        assert!(reveal.shown().is_empty(), "{key}: never asked");
    }
}

#[test]
fn a_folder_that_did_not_open_is_told_in_the_windows_language() {
    let folder = PathBuf::from("KeyXtend").join("licenses");
    let (mut r, _reveal) = over(&folder);
    let name = format!("KeyXtend{MAIN_SEPARATOR}licenses");
    for (tag, want) in [
        ("fr", format!("Le dossier {name} ne s’est pas ouvert.")),
        ("ar", format!("لم يُفتح المجلد {name}.")),
    ] {
        r.lang(tag);
        assert!(!press(&r, "parts"), "{tag}");
        assert_eq!(r.row("parts")["note"], want);
    }
}

#[test]
fn a_folder_in_no_other_is_named_whole() {
    let folder = Path::new(MAIN_SEPARATOR_STR).join("licenses");
    let (r, _reveal) = over(&folder);
    r.rig.hub.settings_reveal(None);
    assert!(!press(&r, "parts"));
    let want = format!("The folder {} did not open.", folder.display());
    assert_eq!(r.row("parts")["note"], want);
}

#[test]
fn a_folder_the_app_never_named_opens_nothing_and_has_no_name_to_tell() {
    let r = SetRig::new();
    assert!(!press(&r, "settings_folder"), "no folder, no reveal");
    assert_eq!(r.row("settings_folder")["note"], Json::Null);
}
