//! The Settings window's own pairs (SetHead.qml, SetRail.qml, SetPageHead.qml, SetRow.qml, SetKey.qml, SetSwitch.qml,
//! SetCard.qml, SetItem.qml, SetFeatures.qml, SetBand.qml, SetLangs.qml): each reads in every theme and mode and in high
//! contrast, each part is checked where its theme draws it, and each part takes its theme's shadows.

use super::*;
use crate::Cap;
use crate::contrast::{WCAG_AA, WCAG_SHAPES, contrast};
use crate::drawn::settings::{
    ASIDE, BADGE, CARD, CARD_LINE, CARD_RING, CHOSEN, CODE, ICON, KNOB, KNOB_ON, LIST_TILE, LIT,
    LIT_ICON, NAME, OFF_HINT, OWN, OWN_ON, PICKED, ROW, SEG, SEG_LIT, STATUS, TICKED_TILE, TIP,
};
use crate::look::SettingsShadows;
use crate::palette::Shadow;

/// The pairs every view draws.
const ALWAYS: [&str; 20] = [
    CODE,
    OWN,
    OWN_ON,
    BADGE,
    TIP,
    NAME,
    LIT,
    ICON,
    ROW,
    LIT_ICON,
    OFF_HINT,
    CARD,
    CARD_LINE,
    CARD_RING,
    CHOSEN,
    ASIDE,
    LIST_TILE,
    TICKED_TILE,
    PICKED,
    STATUS,
];

/// The pairs of the parts `v`'s theme draws: Native's sunken selector outside high contrast, Dolch's knob.
fn parts(v: &LookView) -> Vec<&'static str> {
    let mut names = Vec::new();
    if matches!(v.look.cap, Cap::Flat {}) && !v.contrast {
        names.extend([SEG, SEG_LIT]);
    }
    if matches!(v.look.cap, Cap::Skirt { .. }) {
        names.extend([KNOB, KNOB_ON]);
    }
    names
}

#[test]
fn every_settings_pair_reads_in_every_theme_and_mode_and_in_high_contrast() {
    let t = themes();
    for sys in [SysLook::default(), hc()] {
        for (at, v) in views(&t, &sys) {
            let all = drawn(&v, TEST_ROW_PX);
            for name in ALWAYS.into_iter().chain(parts(&v)) {
                let d = all.iter().find(|d| d.name == name);
                let d = d.unwrap_or_else(|| panic!("{at}: {name} is checked"));
                assert!(d.ratio() >= d.min, "{at}: {name} is {:.2}:1", d.ratio());
            }
        }
    }
}

#[test]
fn each_part_is_checked_only_where_its_theme_draws_it() {
    let t = themes();
    for sys in [SysLook::default(), hc()] {
        for (at, v) in views(&t, &sys) {
            let (all, mine) = (drawn(&v, TEST_ROW_PX), parts(&v));
            for name in [SEG, SEG_LIT, KNOB, KNOB_ON] {
                let checked = all.iter().any(|d| d.name == name);
                assert_eq!(checked, mine.contains(&name), "{at}: {name}");
            }
        }
    }
}

#[test]
fn dolchs_knob_reads_on_its_well_by_its_face_or_its_edge() {
    let t = themes();
    for (at, v) in views(&t, &SysLook::default()) {
        if !matches!(v.look.cap, Cap::Skirt { .. }) {
            continue;
        }
        let (p, all) = (&v.palette, drawn(&v, TEST_ROW_PX));
        let off = Rgba::BLACK.over(p.plate, t.shape.settings.controls.pit_shade);
        assert_eq!(v.off_well, off, "{at}: the well QML draws off");
        for (name, well) in [(KNOB, off), (KNOB_ON, p.on)] {
            let d = all.iter().find(|d| d.name == name).expect(name);
            assert_eq!(d.bg, well, "{at}: {name}'s well");
            let face = contrast(p.key, well) >= contrast(p.legend, well);
            let clearer = if face { p.key } else { p.legend };
            assert_eq!(d.ink, clearer, "{at}: the clearer of face and edge");
            assert!(d.min >= WCAG_SHAPES, "{at}: {name} as a shape");
        }
    }
}

/// One mock-up layer: whether it is inset, then x, y, blur and spread, and its colour.
fn layer(inset: bool, [x, y, blur, spread]: [f32; 4], color: &str) -> Shadow {
    let color = Rgba::parse(color).expect("a colour");
    Shadow {
        inset,
        x,
        y,
        blur,
        spread,
        color,
    }
}

#[test]
fn each_theme_shades_its_own_settings_parts_and_high_contrast_none() {
    let t = themes();
    let find = |id: &str| t.find(id).expect(id).look.settings.clone();
    let none = SettingsShadows::default();
    let native = find("native");
    let lift = layer(false, [0.0, 1.0, 3.0, 0.0], "#0000002E");
    assert_eq!(native.lift, [lift], "native .seg .kc.on");
    assert_eq!(
        (native.pit, native.knob),
        (none.pit.clone(), none.knob.clone())
    );
    let dolch = find("dolch");
    let well = |c| [layer(true, [0.0, 1.0, 3.0, 0.0], c)];
    assert_eq!(dolch.pit, well("#00000066"), "dolch .trk");
    assert_eq!(
        dolch.pit_on,
        well("#00000059"),
        "dolch .sw[aria-checked] .trk"
    );
    let knob = layer(false, [0.0, 1.0, 1.0, 0.0], "#00000059");
    assert_eq!(dolch.knob, [knob], "dolch .kn");
    assert!(dolch.lift.is_empty(), "Dolch's segments are keycaps");
    assert_eq!(find("et66"), none, "ET66 draws none of these parts");
    for (at, v) in views(&t, &hc()) {
        assert_eq!(v.look.settings, none, "{at}: effects are off");
    }
}

#[test]
fn a_row_not_live_fades_its_hint_by_the_off_share_only_while_it_reads() {
    let t = themes();
    for sys in [SysLook::default(), hc()] {
        for (at, v) in views(&t, &sys) {
            let p = &v.palette;
            let faded = p
                .pop_muted
                .over(p.pop_bg, t.shape.settings.page.off_hint_share);
            let want = if v.contrast {
                p.pop_muted
            } else if contrast(faded, p.pop_bg) >= WCAG_AA {
                faded
            } else {
                v.off_ink
            };
            assert_eq!(v.off_ink, want, "{at}: .row.off .lb small opacity .85");
            assert!(
                contrast(v.off_ink, p.pop_bg) >= WCAG_AA,
                "{at}: it still reads"
            );
        }
    }
}

#[test]
fn the_lit_section_takes_the_selections_ink_and_natives_ring() {
    let t = themes();
    for sys in [SysLook::default(), hc()] {
        for (at, v) in views(&t, &sys) {
            let all = drawn(&v, TEST_ROW_PX);
            let find = |name: &str| all.iter().find(|d| d.name == name).expect(name);
            let lit = find(LIT);
            assert_eq!(lit.ink, v.sel_ink, "{at}");
            assert_eq!(lit.bg, v.palette.pop_sel.on(v.palette.plate), "{at}");
            let native = matches!(v.look.cap, Cap::Flat {}) && !v.contrast;
            let icon = if native { v.palette.ring } else { v.sel_ink };
            assert_eq!(find(LIT_ICON).ink, icon, "{at}: settings.css .rk.on .i");
        }
    }
}

#[test]
fn a_status_band_takes_the_warning_pair_and_a_list_tile_the_selections_ink() {
    let t = themes();
    for sys in [SysLook::default(), hc()] {
        for (at, v) in views(&t, &sys) {
            let (p, all) = (&v.palette, drawn(&v, TEST_ROW_PX));
            let find = |name: &str| all.iter().find(|d| d.name == name).expect(name);
            let ink = if v.contrast { v.sel_ink } else { p.warn_ink };
            assert_eq!(
                (find(STATUS).ink, find(STATUS).bg),
                (ink, p.warn),
                "{at}: .stat"
            );
            assert_eq!(find(LIST_TILE).ink, v.sel_ink, "{at}: .tile");
            assert_eq!(find(PICKED).bg, p.pop_sel.on(p.pop_bg), "{at}: .lrow.sel");
            assert_eq!(
                (find(TIP).ink, find(TIP).bg),
                (p.pop_bg, p.pop_ink),
                "{at}: .tipb"
            );
            assert_eq!(
                (find(BADGE).ink, find(BADGE).bg),
                (p.badge_ink, p.badge_bg),
                "{at}: .tbadge"
            );
        }
    }
}
