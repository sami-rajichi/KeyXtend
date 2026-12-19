//! The absent UI ports: guard, screens, look, backdrop, instance, tray, memory, speaker, reveal, Esc watch, open apps
//! and the hidden-run probe.

use super::folder;
use crate::absent::{
    NOT_BUILT, NoApps, NoBackdrop, NoEsc, NoHidden, NoInstance, NoLook, NoMemory, NoReveal,
    NoScreens, NoSpeaker, NoTray, NoWindowGuard,
};
use crate::ui::{
    AppsAsk, Backdrop, BackdropKind, ClipId, Command, EscWatch, Hidden, HiddenCopy, HiddenError,
    Instance, Memory, OpenApps, Probe, Reveal, RevealError, Screens, Speaker, SpeakerConfig,
    SysLook, SystemLook, Tray, TrayImage, UiError, WindowGuard,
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
    assert!(NoScreens.work_areas().is_empty());
    assert_eq!(NoScreens.cursor(), Err(REFUSED));
    assert_eq!(NoLook.read(), SysLook::default());
    assert_eq!(NoLook.watch(Box::new(|_| {})).err(), Some(REFUSED));
    assert!(NoLook.ui_language().is_empty());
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
fn no_tray_icon_shows_and_no_sound_plays() {
    let image = TrayImage::new(1, 1, vec![0; 4]).unwrap();
    assert_eq!(NoTray.icon_px(), 0);
    assert_eq!(
        NoTray.show(&image, "tip", Box::new(|_| {})).err(),
        Some(REFUSED)
    );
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
    assert!(NoApps.list(ask).is_empty());
}

#[test]
fn no_run_is_hidden_and_no_hidden_copy_is_there() {
    assert_eq!(NoHidden.probe(&folder()), Ok(Probe::Normal));
    assert_eq!(NoHidden.copies(), Ok(Vec::new()));
    let copy = HiddenCopy::new(folder(), "Pkg_x".into(), "App".into());
    assert_eq!(NoHidden.remove(&copy), Err(HiddenError::Refused));
}
