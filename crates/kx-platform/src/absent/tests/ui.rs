//! The absent UI ports: guard, screens, look, backdrop, instance, tray, taskbar button, memory, speaker, reveal, Esc
//! watch, open apps, start at sign-in, the alert and the hidden-run probe.

use super::folder;
use crate::absent::{
    NOT_BUILT, NoAlert, NoApps, NoBackdrop, NoEsc, NoHidden, NoInstance, NoLook, NoMemory,
    NoReveal, NoScreens, NoSignIn, NoSpeaker, NoTaskButton, NoTray, NoWindowGuard,
};
use crate::ui::{
    Alert, AlertText, AppsAsk, Backdrop, BackdropKind, ClipId, Command, EscWatch, Hidden,
    HiddenCopy, HiddenError, Instance, Memory, OpenApps, Probe, Reveal, RevealError, Screens,
    SignIn, Speaker, SpeakerConfig, SysLook, SystemLook, TaskButton, Tray, TrayImage, UiError,
    WindowGuard,
};
use std::time::Duration;

/// The refusal every absent UI call gives.
const REFUSED: UiError = UiError::Refused(NOT_BUILT);

#[test]
fn no_window_is_guarded_and_no_other_app_is_known() {
    let g = NoWindowGuard;
    assert_eq!(g.guard_own(&[], Some("keyboard")), Err(REFUSED));
    assert_eq!(g.shape("keyboard", &[]), Err(REFUSED));
    assert_eq!(g.lift_alone("tip"), Err(REFUSED));
    assert_eq!(g.watch_entries("keyboard"), Err(REFUSED));
    assert_eq!(g.lay_under("outline", "keyboard"), Err(REFUSED));
    assert_eq!(g.lay_low("frozen"), Err(REFUSED));
    assert_eq!(g.mark_pages("list"), Err(REFUSED));
    assert_eq!(g.shield("snip", true), Err(REFUSED));
    g.unwatch_entries("keyboard");
    g.give_back(None);
    g.cap_lifts(1, Duration::ZERO);
    assert_eq!(g.last_front(), None);
}

#[test]
fn no_screen_or_pointer_and_the_default_look_never_changes() {
    assert_eq!(NoScreens.work_areas(), []);
    assert_eq!(NoScreens.cursor(), Err(REFUSED));
    assert_eq!(NoLook.read(), SysLook::default());
    assert_eq!(NoLook.watch(Box::new(|_| {})).err(), Some(REFUSED));
    assert_eq!(NoLook.ui_language(), "");
}

#[test]
fn only_the_plain_plate_is_no_error() {
    assert_eq!(
        NoBackdrop.apply("keyboard", BackdropKind::None, true),
        Ok(())
    );
    for kind in [BackdropKind::Mica, BackdropKind::Acrylic] {
        assert_eq!(NoBackdrop.apply("keyboard", kind, false), Err(REFUSED));
    }
}

#[test]
fn every_copy_runs_unchecked_and_reaches_no_other() {
    let mut claim = NoInstance.claim().ok().unwrap();
    assert_eq!(claim.listen(Box::new(|_| {})), Err(REFUSED));
    claim.deafen();
    assert_eq!(NoInstance.send(Command::Show), Err(UiError::NoWindow));
    assert_eq!(NoInstance.end_stuck(Duration::ZERO), Err(UiError::NoWindow));
    assert!(!NoInstance.reaches(), "a later copy knows it reaches none");
}

#[test]
fn no_tray_icon_or_taskbar_button_shows_and_no_sound_plays() {
    let image = TrayImage::new(1, 1, vec![0; 4]).unwrap();
    assert_eq!(NoTray.icon_px(), 0);
    assert_eq!(
        NoTray.show(&image, "tip", Box::new(|_| {})).err(),
        Some(REFUSED)
    );
    assert_eq!(NoTaskButton.dress("settings", &image), Err(REFUSED));
    NoTaskButton.undress("settings");
    assert_eq!(NoMemory.decommit(), Ok(()));
    let config = SpeakerConfig {
        voices: 1,
        idle_ms: 0,
    };
    NoSpeaker.prepare(Vec::new(), config);
    NoSpeaker.play(ClipId::new(1), 1.0);
}

#[test]
fn no_folder_shows_no_esc_is_heard_and_no_app_is_listed() {
    assert_eq!(
        NoReveal.show(&folder()),
        Err(RevealError::Refused(NOT_BUILT))
    );
    assert_eq!(NoEsc.watch(Box::new(|| {})).err(), Some(REFUSED));
    let ask = AppsAsk {
        most: 1,
        icon_px: 0,
        icon_wait: Duration::ZERO,
        list_wait: Duration::ZERO,
    };
    assert_eq!(NoApps.list(ask), []);
}

#[test]
fn no_run_is_hidden_and_no_hidden_copy_is_there() {
    assert_eq!(NoHidden.probe(&folder()), Ok(Probe::Normal));
    assert_eq!(NoHidden.copies(), Ok(Vec::new()));
    let copy = HiddenCopy::new(folder(), "Pkg_x".into(), "App".into());
    assert_eq!(NoHidden.remove(&copy), Err(HiddenError::Refused));
}

#[test]
fn no_start_at_sign_in_is_offered_or_changed() {
    assert!(!NoSignIn.offered(), "Settings hides the row");
    assert!(!NoSignIn.adds_at_first(), "nothing is added by itself");
    assert_eq!(NoSignIn.state(), Err(REFUSED));
    assert_eq!(
        (NoSignIn.add(), NoSignIn.remove()),
        (Err(REFUSED), Err(REFUSED))
    );
}

#[test]
fn no_alert_is_offered_and_none_shows() {
    let said = AlertText {
        title: "KeyXtend".into(),
        text: "It could not start.".into(),
        rtl: false,
    };
    assert!(!NoAlert.offered());
    assert_eq!(NoAlert.language(), "");
    assert_eq!(NoAlert.show(&said), Err(REFUSED));
}
