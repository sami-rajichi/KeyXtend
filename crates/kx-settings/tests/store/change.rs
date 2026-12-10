//! Changing and saving: checked changes, changes-only text and the unsaved notice.

use crate::spec::{DEFAULTS, HOLD, defaults_with, folder, open, saved, table, with_file};
use kx_module_api::{ModuleId, Notice, SettingsError, SettingsSpec, keys};
use kx_settings::{Files, NOT_A_SETTING, SaveError, Store, StoreError, VERSION_KEY};
use std::fs;
use toml::{Table, Value};

/// A module whose validator lets any key through.
const LAX: ModuleId = ModuleId::new("lax");

/// Accepts every table, as a validator without `deny_unknown_fields` would.
#[allow(clippy::unnecessary_wraps, reason = "matches the validator signature")]
fn anything(_: &Table) -> Result<(), SettingsError> {
    Ok(())
}

/// The lax module's spec: one setting.
static LAX_SPEC: SettingsSpec = SettingsSpec {
    version: 1,
    defaults: "level = 1\n",
    migrations: &[],
    validate: anything,
    page: "",
    live: false,
    offers: None,
};

/// The notice for a failed save.
fn unsaved() -> Notice {
    Notice::plain(keys::SETTINGS_UNSAVED)
}

#[test]
fn set_to_a_default_removes_the_key_from_the_text() {
    let (_dir, files) = with_file("todefault", "[hold]\nmax_ms = 900\nsound = false\n");
    let (mut store, _) = open(&files);
    store.set(HOLD, "max_ms", Value::Integer(500)).unwrap();
    assert_eq!(store.get(HOLD), Some(&defaults_with("sound = false")));
    assert_eq!(
        store.to_text().unwrap(),
        saved("[hold]\nversion = 3\nsound = false\n")
    );
    store.set(HOLD, "sound", Value::Boolean(true)).unwrap();
    assert_eq!(store.to_text().unwrap(), saved(""));
    assert!(store.needs_save());
}

#[test]
fn an_invalid_value_returns_the_error_and_changes_nothing() {
    let (_dir, files) = with_file("invalid", "[hold]\nmax_ms = 900\n");
    let (mut store, _) = open(&files);
    let before = store.to_text().unwrap();
    let above = store.set(HOLD, "min_ms", Value::Integer(901));
    assert!(matches!(
        above,
        Err(StoreError::Settings(SettingsError::Invalid(_)))
    ));
    let typed = store.set(HOLD, "sound", Value::String("loud".into()));
    assert!(matches!(
        typed,
        Err(StoreError::Settings(SettingsError::Parse(_)))
    ));
    assert_eq!(store.get(HOLD), Some(&defaults_with("max_ms = 900")));
    assert_eq!(store.to_text().unwrap(), before);
    assert!(!store.needs_save());
}

#[test]
fn set_refuses_unknown_modules_newer_sections_and_the_version_key() {
    let other = ModuleId::new("other");
    let (_dir, files) = folder("refuse");
    let (mut store, _) = open(&files);
    let unknown = store.set(other, "max_ms", Value::Integer(1));
    assert!(matches!(unknown, Err(StoreError::Unknown(id)) if id == other));
    let reserved = store.set(HOLD, VERSION_KEY, Value::Integer(3));
    assert!(matches!(reserved, Err(StoreError::Reserved)));
    let (_dir, files) = with_file("refusenewer", "[hold]\nversion = 4\n");
    let (mut store, _) = open(&files);
    let newer = store.set(HOLD, "max_ms", Value::Integer(900));
    assert!(matches!(newer, Err(StoreError::Newer(id)) if id == HOLD));
    assert_eq!(store.to_text().unwrap(), saved("[hold]\nversion = 4\n"));
}

#[test]
fn a_key_the_defaults_lack_is_refused_even_by_a_lax_validator() {
    let (_dir, files) = folder("laxkey");
    let (mut store, _) = Store::load(files, &[(LAX, &LAX_SPEC)]);
    let stray = store.set(LAX, "stray", Value::Integer(2));
    let not_a_setting = SettingsError::Invalid(NOT_A_SETTING.to_owned());
    assert!(matches!(stray, Err(StoreError::Settings(e)) if e == not_a_setting));
    assert_eq!(store.get(LAX), Some(&table("level = 1")));
    assert!(
        !store.needs_save(),
        "nothing to save, as a load would reset it"
    );
    assert!(matches!(
        store.set(LAX, "level", Value::Integer(2)),
        Ok(true)
    ));
}

#[test]
fn set_all_checks_the_values_together_and_changes_all_or_nothing() {
    let (_dir, files) = folder("together");
    let (mut store, _) = open(&files);
    let alone = store.set(HOLD, "min_ms", Value::Integer(800));
    assert!(alone.is_err(), "above the maximum on its own");
    let both = "min_ms = 800\nmax_ms = 900";
    assert!(store.set_all(HOLD, table(both)).unwrap());
    assert_eq!(store.get(HOLD), Some(&defaults_with(both)));
    let bad = store.set_all(HOLD, table("max_ms = 1000\nsound = \"loud\""));
    assert!(matches!(
        bad,
        Err(StoreError::Settings(SettingsError::Parse(_)))
    ));
    assert_eq!(
        store.get(HOLD),
        Some(&defaults_with(both)),
        "no part of a refused batch"
    );
    let reserved = store.set_all(HOLD, table("version = 3\nsound = false"));
    assert!(matches!(reserved, Err(StoreError::Reserved)));
    assert!(!store.set_all(HOLD, table("")).unwrap(), "an empty batch");
}

#[test]
fn check_all_answers_as_set_all_and_changes_nothing() {
    let (_dir, files) = with_file("check", "[hold]\nmax_ms = 900\n");
    let (mut store, _) = open(&files);
    let before = store.to_text().unwrap();
    let batches = [
        "min_ms = 800",
        "min_ms = 950",
        "sound = 1",
        "stray = 1",
        "version = 3",
    ];
    for batch in batches {
        let checked = store.check_all(HOLD, &table(batch));
        assert_eq!(store.to_text().unwrap(), before, "checking changes nothing");
        assert!(!store.needs_save());
        let set = store.set_all(HOLD, table(batch)).map(drop);
        assert_eq!(format!("{checked:?}"), format!("{set:?}"), "{batch}");
        store = open(&files).0;
    }
    let other = ModuleId::new("other");
    let unknown = store.check_all(other, &table("min_ms = 1"));
    assert!(matches!(unknown, Err(StoreError::Unknown(id)) if id == other));
    assert_eq!(store.defaults(HOLD), Some(&table(DEFAULTS)));
    assert!(!store.is_newer(HOLD) && store.defaults(other).is_none());
    let (_dir, files) = with_file("checknewer", "[hold]\nversion = 4\n");
    let (store, _) = open(&files);
    let newer = store.check_all(HOLD, &table("max_ms = 900"));
    assert!(matches!(newer, Err(StoreError::Newer(id)) if id == HOLD));
    assert!(store.is_newer(HOLD));
}

#[test]
fn setting_the_current_value_changes_nothing() {
    let (_dir, files) = folder("same");
    let (mut store, _) = open(&files);
    let changed = store.set(HOLD, "max_ms", Value::Integer(500)).unwrap();
    assert!(!changed, "the value was already 500");
    assert!(!store.needs_save());
    assert_eq!(store.get(HOLD), Some(&table(DEFAULTS)));
}

#[test]
fn set_says_whether_the_stored_value_changed() {
    let (_dir, files) = folder("changed");
    let (mut store, _) = open(&files);
    assert!(store.set(HOLD, "max_ms", Value::Integer(900)).unwrap());
    assert!(!store.set(HOLD, "max_ms", Value::Integer(900)).unwrap());
    assert!(store.set(HOLD, "max_ms", Value::Integer(500)).unwrap());
}

#[test]
fn the_text_puts_the_version_first_then_the_changes() {
    let (_dir, files) = folder("order");
    let (mut store, _) = open(&files);
    store.set(HOLD, "sound", Value::Boolean(false)).unwrap();
    store.set(HOLD, "max_ms", Value::Integer(900)).unwrap();
    let text = saved("[hold]\nversion = 3\nmax_ms = 900\nsound = false\n");
    assert_eq!(store.to_text().unwrap(), text);
}

#[test]
fn a_change_saved_then_loaded_gives_the_same_settings() {
    let (_dir, files) = folder("roundtrip");
    let (mut store, _) = open(&files);
    store.set(HOLD, "max_ms", Value::Integer(900)).unwrap();
    store.set(HOLD, "min_ms", Value::Integer(800)).unwrap();
    assert!(store.needs_save());
    store.save().unwrap();
    assert!(!store.needs_save());
    let (again, report) = open(&files);
    assert!(report.notices.is_empty());
    assert_eq!(again.get(HOLD), store.get(HOLD));
    assert_eq!(again.to_text().unwrap(), store.to_text().unwrap());
    assert_eq!(
        fs::read_to_string(&files.settings).unwrap(),
        store.to_text().unwrap()
    );
}

#[test]
fn a_failed_save_warns_once_until_a_save_succeeds() {
    let (dir, _) = folder("unsaved");
    let files = Files::new(&dir.path().join("data"));
    let (mut store, _) = open(&files);
    store.set(HOLD, "max_ms", Value::Integer(900)).unwrap();
    fs::write(&files.dir, "a file where the folder goes").unwrap();
    let first = store.save().unwrap_err();
    assert!(matches!(
        first.error,
        StoreError::File(SaveError::CreateDir { .. })
    ));
    assert_eq!(first.notice, Some(unsaved()));
    assert_eq!(store.save().unwrap_err().notice, None);
    assert!(store.needs_save());
    fs::remove_file(&files.dir).unwrap();
    store.save().unwrap();
    fs::create_dir(&files.temp).unwrap();
    assert_eq!(store.save().unwrap_err().notice, Some(unsaved()));
}
