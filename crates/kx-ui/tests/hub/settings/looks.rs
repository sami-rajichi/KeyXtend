//! The theme cards' pictures (P13 Task 12): each shipped theme's light and dark look by id, cut from kx-theme's look
//! view to what a miniature keyboard draws, in the theme's own colours even in high contrast; each card's line and the
//! Look page's note.

use super::{SetRig, one, quiet};
use crate::Rig;
use kx_module_api::page::Section;
use kx_platform::ui::{Accent, SysColors, SysLook};
use kx_theme::contrast::WCAG_AA;
use kx_theme::{LookChoice, ModeChoice, Themes, look_view};
use kx_ui::UiSettings;
use serde_json::Value as Json;

/// What a picture paints from the palette, by the look view's own names.
const INKS: [&str; 6] = ["plate", "key", "key_mod", "enter", "danger", "skirt"];
/// What a picture builds from the theme's look, by the look view's own names.
const SHAPES: [&str; 3] = ["cap", "key_radius_px", "window_radius_px"];

/// The pictures the hub gives, read back.
fn looks(rig: &Rig) -> Json {
    serde_json::from_str(&rig.hub.settings_looks()).unwrap()
}

/// The look view of theme `id` in `mode` while the system looks like `sys`, as JSON.
fn want(t: &Themes, id: &str, mode: ModeChoice, sys: &SysLook, row: Option<f32>) -> Json {
    let choice = LookChoice {
        theme: id.to_owned(),
        mode,
        follow_accent: true,
        reduced_motion: false,
        min_contrast: WCAG_AA,
    };
    let text = serde_json::to_string(&look_view(t, &choice, sys, row).unwrap()).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Checks that `got` draws what look view `view` does, and nothing more.
fn same(got: &Json, view: &Json, at: &str) {
    for (part, names) in [("palette", &INKS[..]), ("look", &SHAPES[..])] {
        let keys: Vec<&String> = got[part].as_object().unwrap().keys().collect();
        assert_eq!(keys.len(), names.len(), "{at}: {keys:?}");
        for name in names {
            assert_eq!(got[part][name], view[part][name], "{at}: {part}.{name}");
        }
    }
}

#[test]
fn each_shipped_theme_gives_its_light_and_dark_picture_by_id() {
    let rig = Rig::new();
    let t = Themes::shipped().unwrap();
    let got = looks(&rig);
    let ids: Vec<&str> = t.list.iter().map(|th| th.look.id.as_str()).collect();
    let mut keys: Vec<&str> = got
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut sorted = ids.clone();
    keys.sort_unstable();
    sorted.sort_unstable();
    assert_eq!(keys, sorted, "one per shipped theme");
    let sys = SysLook::default();
    for id in ids {
        for (mode, name) in [(ModeChoice::Light, "light"), (ModeChoice::Dark, "dark")] {
            same(&got[id][name], &want(&t, id, mode, &sys, None), id);
        }
        assert_ne!(got[id]["light"], got[id]["dark"], "{id}: two modes");
    }
}

#[test]
fn the_pictures_keep_each_themes_own_colours_in_high_contrast() {
    let rig = Rig::new();
    let colours = SysColors {
        window: [0, 0, 0, 0xFF],
        window_text: [0xFF; 4],
        highlight: [0x1A, 0xEB, 0xFF, 0xFF],
        highlight_text: [5, 5, 5, 0xFF],
        button: [0x10, 0x10, 0x10, 0xFF],
        button_text: [0xFF, 0xFF, 0, 0xFF],
        gray_text: [0x3F, 0xF2, 0x3F, 0xFF],
    };
    rig.hub.set_sys(SysLook {
        contrast: Some(colours),
        ..SysLook::default()
    });
    let t = Themes::shipped().unwrap();
    let got = looks(&rig);
    let own = SysLook::default();
    for th in &t.list {
        let id = th.look.id.as_str();
        same(
            &got[id]["dark"],
            &want(&t, id, ModeChoice::Dark, &own, None),
            id,
        );
    }
}

/// A Windows teal accent, which Native takes on Enter.
const TEAL: [u8; 4] = [0x1D, 0x69, 0x78, 0xFF];

#[test]
fn a_theme_that_takes_the_accent_shows_it_on_the_faces_row() {
    let (rig, face, mut host) = Rig::with_face();
    let mut s = UiSettings::from_defaults().unwrap();
    s.follow_accent = true;
    let sys = SysLook {
        accent: Some(Accent {
            on_light: TEAL,
            on_dark: TEAL,
        }),
        ..SysLook::default()
    };
    rig.hub.set_sys(sys);
    rig.hub.attach(s, face, host.handle());
    let row = Some(crate::board::row());
    let t = Themes::shipped().unwrap();
    let got = looks(&rig);
    for th in &t.list {
        let id = th.look.id.as_str();
        same(
            &got[id]["light"],
            &want(&t, id, ModeChoice::Light, &sys, row),
            id,
        );
    }
}

/// The choices of `row`.
fn choices(row: &Json) -> &Vec<Json> {
    row["choices"].as_array().unwrap()
}

#[test]
fn each_card_carries_its_line_and_the_mode_row_its_note() {
    let (rig, t) = (SetRig::new(), super::en());
    for (section, key) in [(Section::Look, "theme"), (Section::Languages, "lang_key")] {
        rig.go(&kx_ui::i18n::spelled(section));
        let row = rig.row(key);
        for c in choices(&row) {
            let id = c["id"].as_str().unwrap();
            let line = t.set_line(section, key, id).expect("a line");
            assert_eq!(c["line"], line.as_str(), "{key}: {id}");
        }
        assert!(row.get("aside").is_none(), "{key}: no note");
    }
    rig.go("look");
    let mode = rig.row("mode");
    let note = t.set_aside(Section::Look, "mode").expect("the note");
    assert_eq!(mode["aside"], note.as_str());
    assert!(
        choices(&mode).iter().all(|c| c.get("line").is_none()),
        "segments have none"
    );
}

#[test]
fn a_cards_pick_saves_the_ui_theme_through_its_own_handle() {
    let rig = SetRig::new();
    rig.go("look");
    let t = Themes::shipped().unwrap();
    let id = t.list[1].look.id.clone();
    assert!(rig.act(kx_ui::settings_acts::PICK, "ui", "theme", 1));
    assert_eq!(rig.row("theme")["choices"][1]["on"], true, "lit at once");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let saved = one("theme", id.clone().into());
    assert_eq!(rig.host.sink.writes(), [(kx_ui::ID, saved)]);
    assert_eq!(rig.rig.hub.settings().theme, id, "applied live");
}
