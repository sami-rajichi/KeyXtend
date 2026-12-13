//! The look: the look view JSON, following the system look, the debug churn's theme step, the light or dark switch,
//! backdrops and the accent, which the drawn check measures on the face's own board row.

use crate::Rig;
use kx_module_api::{HostOs, WriteError};
use kx_platform::ui::{Accent, BackdropKind, SysLook, UiError};
use kx_theme::contrast::WCAG_AA;
use kx_theme::drawn::low;
use kx_theme::{LookChoice, Mode, ModeChoice, Rgba, Themes, look_view};
use kx_ui::{Backdrop, UiSettings, Wake};
use serde_json::Value;

/// The look JSON read back.
fn look(rig: &Rig) -> Value {
    serde_json::from_str(&rig.hub.look_json()).unwrap()
}

#[test]
fn the_look_view_draws_the_chosen_theme_in_the_mode_shown() {
    let rig = Rig::new();
    let v = look(&rig);
    assert_eq!(v["dark"], false);
    assert_eq!(v["look"]["id"], "native");
    rig.hub.set_sys(SysLook {
        dark: true,
        ..SysLook::default()
    });
    assert_eq!(rig.wakes(), [Wake::Look]);
    assert_eq!(look(&rig)["dark"], true, "auto follows the system");
}

#[test]
fn native_draws_with_the_hosts_own_fonts_and_no_other_systems() {
    for os in HostOs::ALL {
        let v = look(&Rig::on(os));
        let t = Themes::shipped().unwrap().on(os);
        let native = &t.find("native").unwrap().look;
        // As JSON text, as the hub writes it, so the f32 metrics read the same.
        let fonts = (
            &native.latin_fonts,
            &native.font_metrics,
            &native.mark_fonts,
        );
        let got = ["latin_fonts", "font_metrics", "mark_fonts"].map(|k| v["look"][k].clone());
        let want = serde_json::to_string(&fonts).unwrap();
        assert_eq!(serde_json::to_string(&got).unwrap(), want, "{os:?}");
        assert!(
            v["look"].get("hosts").is_none(),
            "{os:?}: no other system's fonts"
        );
    }
}

#[test]
fn the_watch_follows_the_system_until_it_drops() {
    let rig = Rig::new();
    let watch = rig.hub.watch().unwrap();
    rig.look.set(SysLook {
        dark: true,
        ..SysLook::default()
    });
    assert_eq!(rig.wakes(), [Wake::Look]);
    drop(watch);
    rig.look.set(SysLook::default());
    assert!(rig.wakes().is_empty());
    assert_eq!(look(&rig)["dark"], true, "the last look heard stays");
    rig.look.set_watch_error(Some(UiError::Refused(2)));
    assert_eq!(rig.hub.watch().err(), Some(UiError::Refused(2)));
}

#[test]
fn the_theme_step_cycles_every_theme_in_order_and_saves_it() {
    let (rig, _face, host) = Rig::with_face();
    let ids: Vec<String> = Themes::shipped()
        .unwrap()
        .list
        .iter()
        .map(|t| t.look.id.clone())
        .collect();
    for want in ids.iter().cycle().skip(1).take(ids.len()) {
        assert!(rig.hub.step_theme());
        assert_eq!(&rig.hub.settings().theme, want);
        assert_eq!(look(&rig)["look"]["id"], want.as_str());
    }
    assert_eq!(host.sink.read_as::<UiSettings>().unwrap().theme, ids[0]);
    assert_eq!(rig.wakes().len(), ids.len());
}

#[test]
fn the_switch_shows_the_other_mode_from_what_shows_now() {
    let (rig, _face, host) = Rig::with_face();
    rig.hub.set_sys(SysLook {
        dark: true,
        ..SysLook::default()
    });
    assert!(rig.hub.flip_mode(), "auto shows dark, so light");
    assert_eq!(rig.hub.settings().mode, ModeChoice::Light);
    assert!(rig.hub.flip_mode());
    assert_eq!(
        host.sink.read_as::<UiSettings>().unwrap().mode,
        ModeChoice::Dark
    );
}

#[test]
fn a_look_change_needs_the_module_and_holds_when_unsaved() {
    let rig = Rig::new();
    assert!(!rig.hub.step_theme(), "no module, no handle");
    let (rig, _face, host) = Rig::with_face();
    host.sink.refuse(Some(WriteError::Unsaved));
    assert!(rig.hub.flip_mode(), "it holds for this run");
    assert_eq!(rig.hub.settings().mode, ModeChoice::Dark);
    host.sink.refuse(Some(WriteError::Refused(kx_ui::ID)));
    assert!(!rig.hub.step_theme());
    assert_eq!(rig.hub.settings().theme, "native");
}

#[test]
fn a_backdrop_is_tried_only_when_chosen_and_a_refusal_leaves_the_plate_solid() {
    let (rig, face, mut host) = Rig::with_face();
    assert!(!rig.hub.backdrop("kb"), "none by default");
    assert!(rig.backdrop.applied().is_empty());
    let mut s = UiSettings::from_defaults().unwrap();
    s.backdrop = Backdrop::Mica;
    s.mode = ModeChoice::Dark;
    rig.hub.attach(s, face, host.handle());
    assert!(rig.hub.backdrop("kb"));
    assert_eq!(
        rig.backdrop.applied(),
        [("kb".into(), BackdropKind::Mica, true)]
    );
    rig.backdrop.set_error(Some(UiError::Refused(1)));
    assert!(!rig.hub.backdrop("kb"));
}

#[test]
fn switching_from_a_material_to_none_clears_it_once() {
    let (rig, face, mut host) = Rig::with_face();
    let mut s = UiSettings::from_defaults().unwrap();
    s.backdrop = Backdrop::Mica;
    rig.hub.attach(s.clone(), face.clone(), host.handle());
    assert!(rig.hub.backdrop("kb"));
    s.backdrop = Backdrop::None;
    rig.hub.attach(s, face, host.handle());
    assert!(!rig.hub.backdrop("kb"), "a solid plate");
    assert!(!rig.hub.backdrop("kb"));
    assert!(!rig.hub.backdrop("list"), "a window never given one");
    let none = ("kb".into(), BackdropKind::None, false);
    assert_eq!(
        rig.backdrop.applied(),
        [("kb".into(), BackdropKind::Mica, false), none]
    );
}

/// Review M5: the keyboard window's title follows its language, so a None after a rename still clears the material,
/// asking for the window by its new title and the old one, then nothing more.
#[test]
fn a_window_renamed_after_its_material_still_loses_it_at_none() {
    let (rig, face, mut host) = Rig::with_face();
    let mut s = UiSettings::from_defaults().unwrap();
    s.backdrop = Backdrop::Mica;
    rig.hub.attach(s.clone(), face.clone(), host.handle());
    assert!(rig.hub.backdrop("keyboard"));
    s.backdrop = Backdrop::None;
    rig.hub.attach(s, face, host.handle());
    assert!(!rig.hub.backdrop("clavier"), "a solid plate");
    assert!(!rig.hub.backdrop("clavier"));
    let none = |t: &str| (t.into(), BackdropKind::None, false);
    let mica = ("keyboard".into(), BackdropKind::Mica, false);
    assert_eq!(
        rig.backdrop.applied(),
        [mica, none("clavier"), none("keyboard")]
    );
}

#[test]
fn the_default_theme_is_a_shipped_one() {
    let theme = UiSettings::from_defaults().unwrap().theme;
    let t = Themes::shipped().unwrap();
    assert!(t.find(&theme).is_some(), "{theme}");
}

/// A Windows teal accent as the system gives it, which Native takes in light mode.
const TEAL: [u8; 4] = [0x1D, 0x69, 0x78, 0xFF];

#[test]
fn every_shipped_theme_passes_the_drawn_check_on_the_boards_own_row() {
    // High contrast draws flat caps, where the row moves nothing; kx-theme's tests cover it.
    let t = Themes::shipped().unwrap();
    for theme in &t.list {
        for mode in [ModeChoice::Light, ModeChoice::Dark] {
            let choice = LookChoice {
                theme: theme.look.id.clone(),
                mode,
                follow_accent: false,
                reduced_motion: false,
                min_contrast: WCAG_AA,
            };
            let v = look_view(&t, &choice, &SysLook::default(), None).unwrap();
            let under = low(&v, crate::board::row());
            assert!(under.is_empty(), "{} {mode:?}: {under:#?}", theme.look.id);
        }
    }
}

#[test]
fn the_accent_is_checked_on_the_faces_row_and_waits_for_a_face() {
    let (rig, face, mut host) = Rig::with_face();
    let mut s = UiSettings::from_defaults().unwrap();
    s.follow_accent = true;
    let accent = Accent {
        on_light: TEAL,
        on_dark: TEAL,
    };
    rig.hub.set_sys(SysLook {
        accent: Some(accent),
        ..SysLook::default()
    });
    rig.hub.attach(s, face, host.handle());
    let enter = |rig: &Rig| look(rig)["palette"]["enter"].clone();
    let teal = serde_json::to_value(Rgba::from(TEAL)).unwrap();
    assert_eq!(enter(&rig), teal, "checked on the face's row");
    rig.hub.detach();
    let own = Themes::shipped().unwrap().list[0]
        .palette(Mode::Light)
        .enter;
    let own = serde_json::to_value(own).unwrap();
    assert_eq!(
        enter(&rig),
        own,
        "no face, no row: the theme keeps its colours"
    );
}
