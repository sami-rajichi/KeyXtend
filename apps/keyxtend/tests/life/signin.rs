//! Start at sign-in over the whole app (ADR-0110): the setting is read before anything starts, a hidden keyboard shows
//! at such a start, the app adds no entry by itself but at a first start with no installer, and Settings' switch saves.

use crate::rig::{APP, Rig, watch};
use crate::slow::{starting, still};
use keyxtend::boot::Boot;
use keyxtend::drain;
use keyxtend::hidden::Run;
use keyxtend::relay::Relay;
use keyxtend::signin::{at_first, leaves};
use kx_module_api::Redacted;
use kx_module_api::page::SIGN_IN;
use kx_platform::ui::{Command, SignIn};
use kx_platform_fake::SignInCall::{Add, Remove};
use kx_settings::{Files, peek};
use kx_ui::settings_acts::{FLIP, SECTION};
use kx_ui::{Mode, Wake};
use serde_json::Value as Json;
use std::fs;
use std::sync::Arc;

/// The settings page's owner for the row, as the kernel's page file names it.
const OWNER: &str = "kernel";
/// A settings file with the start turned off.
const OFF: &str = "[kernel]\nversion = 1\nsign_in = false\n";
/// A settings file that does not read.
const DAMAGED: &str = "[kernel\nbroken";

/// A run started from inside another app, which saves nothing.
fn hidden() -> Run {
    Run::Hidden {
        app: Redacted::new(APP.into()),
        off: Vec::new(),
    }
}

/// The Settings window's row in `boot`, on its section; `None` where it is left out.
fn row(boot: &Boot) -> Option<Json> {
    boot.hub.settings_open();
    assert!(boot.hub.settings_act(SECTION, "", "system", 0));
    let view: Json = serde_json::from_str(&boot.hub.settings_view()).unwrap();
    let rows = view["rows"].as_array().unwrap();
    rows.iter().find(|r| r["key"] == SIGN_IN).cloned()
}

/// The setting saved in `files`; `None` while nothing changed it.
fn saved(files: &Files) -> Option<bool> {
    peek(files)?.get(OWNER)?.get(SIGN_IN)?.as_bool()
}

#[test]
fn a_start_at_sign_in_stays_by_default_and_ends_at_once_when_turned_off() {
    let rig = Rig::new();
    let files = rig.files();
    assert!(!leaves(true, &Run::Normal, &files).unwrap(), "the default");
    fs::write(&files.settings, OFF).unwrap();
    assert!(leaves(true, &Run::Normal, &files).unwrap());
    assert!(!leaves(false, &Run::Normal, &files).unwrap(), "by hand");
    assert_eq!(fs::read_to_string(&files.settings).unwrap(), OFF);
    let left = fs::read_dir(&files.dir).unwrap().count();
    assert_eq!(left, 1, "it leaves no log and no other file");
}

#[test]
fn settings_that_do_not_read_never_take_the_keyboard_away() {
    let rig = Rig::new();
    let files = rig.files();
    fs::write(&files.settings, DAMAGED).unwrap();
    assert!(!leaves(true, &Run::Normal, &files).unwrap());
    fs::write(&files.settings, OFF).unwrap();
    assert!(!leaves(true, &hidden(), &files).unwrap(), "it reads none");
}

/// Another program, such as a backup, may hold the file at the very moment of a sign-in.
#[cfg(windows)]
#[test]
fn a_locked_settings_file_never_takes_the_keyboard_away() {
    let rig = Rig::new();
    let files = rig.files();
    fs::write(&files.settings, OFF).unwrap();
    let held = kx_test_support::lock::hold(&files.settings).unwrap();
    assert!(!leaves(true, &Run::Normal, &files).unwrap());
    drop(held);
    assert!(leaves(true, &Run::Normal, &files).unwrap(), "read again");
}

#[test]
fn a_start_at_sign_in_shows_a_keyboard_kept_hidden() {
    for (sign_in, want) in [(true, vec![Wake::Show]), (false, Vec::new())] {
        let boot = Rig::new().load();
        boot.hub.keep_mode(Mode::Away);
        let wakes = watch(&boot.hub);
        let start = starting(&still());
        Relay::started(Command::Show, sign_in, start).attach(&boot.hub);
        assert_eq!(*wakes.lock().unwrap(), want, "{sign_in}");
    }
}

/// The rig's data folder sits beside the program, as a portable folder's does (ADR-0015).
#[test]
fn a_portable_folder_shows_it_off_and_the_start_adds_no_entry() {
    let rig = Rig::new();
    at_first(&*rig.sign_in, &Run::Normal, &rig.files());
    let mut boot = rig.load();
    boot.start().unwrap();
    assert_eq!(row(&boot).expect("the row shows")["on"], false);
    assert_eq!(rig.sign_in.calls(), []);
    assert!(!rig.files().settings.exists(), "no file either");
}

#[test]
fn the_switch_saves_the_setting_and_the_next_start_at_sign_in_ends_at_once() {
    let rig = Rig::new();
    rig.sign_in.install(true);
    let mut boot = rig.load();
    boot.start().unwrap();
    assert_eq!(row(&boot).expect("the row shows")["on"], true);
    assert!(boot.hub.settings_act(FLIP, OWNER, SIGN_IN, 0));
    let hub = Arc::clone(&boot.hub);
    let thread = drain::spawn(boot.kernel, boot.hub, boot.requests, None, None).unwrap();
    assert!(hub.quit());
    thread.join().unwrap();
    assert_eq!(saved(&rig.files()), Some(false));
    assert!(leaves(true, &Run::Normal, &rig.files()).unwrap());
}

#[test]
fn the_row_is_left_out_where_no_entry_can_be_kept() {
    let rig = Rig::new();
    let mut boot = rig.load_as(&hidden());
    boot.start().unwrap();
    assert_eq!(row(&boot), None, "a run that saves nothing");
    rig.sign_in.set_offered(false);
    let mut boot = rig.load();
    boot.start().unwrap();
    assert_eq!(row(&boot), None, "a system without one");
}

#[test]
fn a_first_start_with_no_installer_adds_the_entry_once() {
    let rig = Rig::new();
    let (port, files) = (&*rig.sign_in, rig.files());
    port.set_adds_at_first(true);
    at_first(port, &hidden(), &files);
    port.set_offered(false);
    at_first(port, &Run::Normal, &files);
    assert_eq!(port.calls(), [], "not from here");
    port.set_offered(true);
    at_first(port, &Run::Normal, &files);
    assert_eq!(port.calls(), [Add]);
    port.remove().unwrap();
    at_first(port, &Run::Normal, &files);
    assert_eq!(port.calls(), [Add, Remove], "a removed entry stays away");
    let mut boot = rig.load();
    boot.start().unwrap();
    // Only the new-version look's question may show at a first start.
    let shown = boot.hub.take_notices();
    let asks = shown.iter().all(|n| n.ask.is_some());
    assert!(asks, "the file reads well: {shown:?}");
}

/// The load sets a damaged file aside before the first start is told, so the broken copy counts as an earlier start.
#[test]
fn a_damaged_settings_file_never_brings_a_removed_entry_back() {
    let rig = Rig::new();
    let (port, files) = (&*rig.sign_in, rig.files());
    port.set_adds_at_first(true);
    fs::write(&files.settings, DAMAGED).unwrap();
    let _boot = rig.load();
    assert!(files.broken.exists() && !files.settings.exists());
    at_first(port, &Run::Normal, &files);
    assert_eq!(port.calls(), []);
}
