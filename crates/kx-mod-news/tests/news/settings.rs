//! The kernel's repair of `[news]`: a bad value resets alone, with the settings notice, and a bad answer asks again.

use std::fs;

use kx_mod_news::{ID, Look, NewsSettings, SPEC};
use kx_module_api::{keys, parse_as};
use kx_settings::{Files, Store};
use kx_test_support::tempdir::TempDir;

/// The `[news]` section read from a file holding `lines`, and the keys of the notices it raised.
fn load(lines: &str) -> (NewsSettings, Vec<&'static str>) {
    let dir = TempDir::new("news-repair").unwrap();
    let files = Files::new(dir.path());
    let text = format!("[news]\nversion = 1\n{lines}");
    fs::write(&files.settings, text).unwrap();
    let (store, report) = Store::load(files, &[(ID, &SPEC)]);
    let notices = report.notices.iter().map(|n| n.key).collect();
    (parse_as(store.get(ID).unwrap()).unwrap(), notices)
}

#[test]
fn a_bad_answer_comes_back_as_a_question_never_as_a_yes() {
    for bad in ["\"yes\"", "true", "1"] {
        let (s, notices) = load(&format!("look = {bad}\nevery_days = 3\n"));
        assert_eq!(notices, [keys::SETTINGS_RESET], "{bad}");
        assert_eq!((s.look, s.every_days), (Look::Ask, 3), "{bad}");
    }
}

#[test]
fn a_saved_answer_and_a_last_look_raise_no_notice() {
    let (s, notices) = load("look = \"off\"\nlooked_at = 1790000000\n");
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!((s.look, s.looked_at), (Look::Off, 1_790_000_000));
}
