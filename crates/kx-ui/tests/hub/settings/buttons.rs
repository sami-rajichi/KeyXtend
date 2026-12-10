//! The page's buttons that open something else: Voice and Snip open their panels as the tray's rows do,
//! Backup page asks the vault module to open Quick-fill on its backup pages, and Open my settings folder shows the
//! folder the app handed over through the platform's reveal. None writes a setting.

use super::SetRig;
use crate::{snip, voice, words};
use kx_module_api::ports::{FillBackup, FillLive, FolderPath, FolderReveal, SnipClick};
use kx_platform_fake::FakeFolderReveal;
use kx_test_support::tempdir::TempDir;
use kx_ui::settings_acts as acts;
use kx_ui::{Mode, Wake};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a test waits for the reveal's own thread.
const WAIT: Duration = Duration::from_secs(10);

/// Presses button row `key`, wherever its page is.
fn press(r: &SetRig, key: &str) -> bool {
    let row = r.find(key);
    assert_eq!(row["action"], key);
    r.act(acts::PRESS, row["owner"].as_str().unwrap(), key, 0)
}

#[test]
fn the_voice_panel_button_opens_the_panel_as_the_trays_row_does() {
    let r = SetRig::new();
    let heard = voice::heard(&r.rig);
    assert!(press(&r, "voice_panel"));
    assert_eq!(heard.sent.opens(), 1);
    assert!(r.sent().is_empty(), "no write");
}

#[test]
fn the_snip_panel_button_opens_the_panel_as_the_trays_row_does() {
    let r = SetRig::new();
    let heard = snip::heard(&r.rig);
    assert!(press(&r, "snip_panel"));
    assert_eq!(heard.sent.clicks(), [SnipClick::Open]);
    assert!(r.sent().is_empty(), "no write");
}

/// No secret is typed into Settings: the vault module opens its own panel, with its own key rules (ADR-0040).
#[test]
fn the_backup_button_asks_the_vault_to_open_its_backup_pages_only_while_it_runs() {
    let r = SetRig::new();
    let (bus, _sent, _subs) = words::heard(&r.rig);
    let asks = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asks);
    let _ear = bus
        .subscribe(move |_: &FillBackup| {
            count.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
    assert!(!press(&r, "backup"), "the vault has not spoken");
    bus.publish(&FillLive { live: true }).unwrap();
    assert!(press(&r, "backup"));
    assert_eq!(asks.load(Ordering::SeqCst), 1);
    bus.publish(&FillLive::OFF).unwrap();
    assert!(!press(&r, "backup"), "the vault stopped");
    assert_eq!(asks.load(Ordering::SeqCst), 1);
    assert!(r.sent().is_empty(), "no write");
}

/// The panel draws only while the keyboard shows, so a closed or minimised one shows first, as for the Dictation row;
/// the keyboard window never takes the focus, so Settings keeps it.
#[test]
fn the_backup_button_shows_a_put_away_keyboard_before_it_asks() {
    for mode in [Mode::Shown, Mode::Away, Mode::Minimised] {
        let r = SetRig::new();
        let (bus, _sent, _subs) = words::heard(&r.rig);
        bus.publish(&FillLive { live: true }).unwrap();
        r.rig.hub.keep_mode(mode);
        r.rig.wakes();
        let (wakes, seen) = (Arc::clone(&r.rig.wakes), Arc::new(Mutex::new(Vec::new())));
        let at_ask = Arc::clone(&seen);
        let _ear = bus
            .subscribe(move |_: &FillBackup| {
                let shown = wakes.lock().unwrap().contains(&Wake::Show);
                at_ask.lock().unwrap().push(shown);
            })
            .unwrap();
        assert!(press(&r, "backup"), "{mode:?}");
        let want = [mode != Mode::Shown];
        assert_eq!(
            *seen.lock().unwrap(),
            want,
            "{mode:?}: shown before the ask"
        );
    }
}

#[test]
fn the_settings_folder_button_shows_the_folder_the_app_handed_over() {
    let r = SetRig::new();
    let dir = TempDir::new("kx-settings-folder").unwrap();
    let reveal = Arc::new(FakeFolderReveal::new());
    assert!(!press(&r, "settings_folder"), "no folder, no reveal");
    r.rig.hub.set_settings_folder(dir.path().to_path_buf());
    assert!(!press(&r, "settings_folder"), "no reveal yet");
    let shared: Arc<dyn FolderReveal> = reveal.clone();
    r.rig.hub.settings_reveal(Some(shared));
    assert!(press(&r, "settings_folder"));
    assert!(reveal.wait_shown(1, WAIT));
    let want = FolderPath::new(dir.path().to_path_buf()).unwrap();
    assert_eq!(reveal.shown(), [want]);
    r.rig.hub.settings_reveal(None);
    assert!(!press(&r, "settings_folder"), "the module stopped");
    assert!(r.sent().is_empty(), "no write");
}
