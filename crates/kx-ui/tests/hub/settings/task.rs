//! The Settings window's own place in the taskbar: an ask waits for the window's object, its icon is drawn at each side
//! a system shows it at, and it alone gets a button there.

use super::SetRig;
use crate::Rig;
use crate::logs::lines_of;
use kx_platform::ui::{Command, TrayImage, UiError};
use kx_ui::SettingsWake;
use std::sync::{Arc, Mutex};

/// What a Settings object made now hears from the hub.
fn made(rig: &Rig) -> Vec<SettingsWake> {
    let woken = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&woken);
    rig.hub
        .set_settings_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    woken.lock().unwrap().clone()
}

/// A pinned button or a command line may ask before the windows are made, as when it starts the app.
#[test]
fn an_ask_before_the_settings_object_waits_for_it_and_opens_once() {
    let rig = Rig::new();
    rig.hub.command(Command::Settings);
    rig.hub.command(Command::Settings);
    assert_eq!(made(&rig), [SettingsWake::Open]);
    assert_eq!(made(&rig), [], "a later object");
}

#[test]
fn the_icon_is_drawn_at_each_side_at_the_screens_scale_and_at_the_large_one() {
    let hub = Rig::new().hub;
    let plain = hub.settings_icon(1.0);
    assert_eq!(plain.sides, [16, 22, 24, 32, 48, 256]);
    assert_eq!(plain.drawings, ["settings", "settings-small"]);
    assert_eq!(plain.small_below, 24);
    let sides = |scale| hub.settings_icon(scale).sides;
    assert_eq!(sides(1.25), [20, 28, 30, 40, 60, 256]);
    assert_eq!(sides(1.5), [24, 33, 36, 48, 72, 256]);
    let most = sides(8.0);
    assert_eq!(most, [128, 176, 192, 256], "none past the large one");
    for odd in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(sides(odd), plain.sides, "{odd}");
    }
}

/// Nothing else the hub does asks for a button: not the keyboard, Snip's panel, a guard run or the window's own ask.
#[test]
fn only_the_settings_window_gets_a_button_under_the_title_it_carries() {
    let mut r = SetRig::new();
    let icon = TrayImage::new(1, 1, vec![0; 4]).unwrap();
    r.rig.hub.command(Command::Show);
    r.rig.hub.snip_open();
    r.rig.hub.settings_open();
    let _ = r.rig.hub.guard(1, None);
    assert_eq!(r.rig.task.asked(), [""; 0]);
    let title = r.rig.hub.settings_title_shown();
    r.lang("fr");
    assert!(r.rig.hub.settings_dress(&icon));
    let shown = r.rig.task.dressed();
    assert_eq!(shown, [(title.clone(), icon.clone())], "the old title");
    r.rig.hub.settings_undress();
    assert_eq!(r.rig.task.dressed(), []);
    r.rig.task.set_error(Some(UiError::NoWindow));
    let warned = lines_of(|| assert!(!r.rig.hub.settings_dress(&icon)));
    assert_eq!(warned.len(), 1, "{warned:?}");
    assert_eq!(r.rig.task.asked(), [title.clone(), title]);
}
