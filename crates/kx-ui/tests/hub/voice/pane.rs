//! Where the Voice panel goes (owner: above the bar; it stays put while a dictation runs): by the spot the bar takes at
//! its widest and tallest, whether or not it shows, the gap above it and centred on it, else below it, never over the
//! keyboard while it fits; shrunk to the larger room, never below the theme's least fit, and always on the work area.

mod off;
mod props;

use super::{Heard, heard, listening_bar, page};
use crate::{DPI, Rig, main_screen};
use kx_module_api::ports::{BarPlace, Rect, VoiceBar, physical};
use kx_theme::Themes;
use kx_ui::Fitted;

/// The panel's size in Qt units, at 100 % one pixel each.
const W: f64 = 600.0;
const H: f64 = 400.0;
/// The bar's room, its widest and tallest, in Qt units.
const ROOM: [f64; 2] = [650.0, 96.0];
/// Windows' 150 % DPI.
const DPI_150: u32 = 144;

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

fn fitted(x: i32, y: i32, fit: f64) -> Fitted {
    Fitted { x, y, fit }
}

/// The bar's room in pixels at 100 %.
fn room() -> [i32; 2] {
    ROOM.map(|v| physical(v, DPI))
}

/// The theme's gaps, to the keyboard and to the screen edge, in pixels at `dpi`.
fn gaps_at(dpi: u32) -> [i32; 2] {
    let themes = Themes::shipped().expect("the shipped themes");
    let gap = themes.shape.panel.gap_px;
    gap.map(|g| physical(f64::from(g), dpi))
}

/// The theme's gaps in pixels at 100 %, and its least fit.
fn theme() -> ([i32; 2], f64) {
    let themes = Themes::shipped().expect("the shipped themes");
    (gaps_at(DPI), f64::from(themes.shape.panel.min_fit))
}

/// The bottom of the main screen's work area.
fn floor() -> i32 {
    let s = main_screen().rect;
    s.y + s.h
}

/// True when the boxes share a pixel.
fn meets(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// The box a panel of `w` by `h` takes at `p`.
fn taken(p: Fitted, w: f64, h: f64) -> Rect {
    #[allow(clippy::cast_possible_truncation, reason = "test sizes are small")]
    let size = |v: f64| (v * p.fit).round() as i32;
    rect(p.x, p.y, size(w), size(h))
}

/// The module draws `bar` at `place`.
fn shows(heard: &Heard, place: BarPlace, bar: VoiceBar) {
    let mut shown = page(1, bar, None);
    shown.place = place;
    heard.view(shown);
}

/// A hub whose view puts a listening bar at `place`, with the bus that keeps it hearing views.
fn placed(place: BarPlace) -> (Rig, Heard) {
    let rig = Rig::new();
    let heard = heard(&rig);
    shows(&heard, place, listening_bar());
    (rig, heard)
}

/// The box a bar of `size` in Qt units takes by the keyboard `kb`, in pixels at 100 %.
fn bar_box(rig: &Rig, kb: Option<Rect>, size: [f64; 2]) -> Rect {
    let at = rig.hub.voice_at(kb, size[0], size[1]).expect("a spot");
    rect(at.x, at.y, physical(size[0], DPI), physical(size[1], DPI))
}

#[test]
fn the_panel_sits_the_gap_above_the_bars_room_centred_on_it() {
    let rig = Rig::new();
    let kb = rect(300, 640, 1000, 400);
    let (gap, [rw, rh]) = (theme().0[0], room());
    let bar = bar_box(&rig, Some(kb), ROOM);
    assert_eq!(bar, rect(800 - rw / 2, 640 - gap - rh, rw, rh));
    let want = fitted(800 - 300, bar.y - gap - 400, 1.0);
    assert_eq!(rig.hub.voice_panel_at(Some(kb), ROOM, W, H), Some(want));
}

#[test]
fn the_panel_takes_the_bars_spot_whether_or_not_the_bar_shows() {
    let rig = Rig::new();
    let heard = heard(&rig);
    let kb = rect(300, 640, 1000, 400);
    let first = rig.hub.voice_panel_at(Some(kb), ROOM, W, H);
    let bar = bar_box(&rig, Some(kb), ROOM);
    let p = taken(first.expect("a spot"), W, H);
    assert_eq!(p.y + p.h + theme().0[0], bar.y, "the gap above the room");
    for shown in [listening_bar(), VoiceBar::Transcribing, VoiceBar::Hidden] {
        shows(&heard, BarPlace::Above, shown);
        assert_eq!(rig.hub.voice_panel_at(Some(kb), ROOM, W, H), first);
    }
}

#[test]
fn with_the_bar_at_the_top_of_the_screen_it_opens_below_the_bar_above_the_keyboard() {
    let (rig, _heard) = placed(BarPlace::Top);
    let (([gap, edge], _), [rw, rh]) = (theme(), room());
    let kb = rect(300, 600, 1000, floor() - 600);
    let bar = bar_box(&rig, Some(kb), ROOM);
    assert_eq!(bar, rect((1920 - rw) / 2, edge, rw, rh));
    let p = rig.hub.voice_panel_at(Some(kb), ROOM, W, H);
    assert_eq!(p, Some(fitted(960 - 300, edge + rh + gap, 1.0)));
    let p = taken(p.unwrap(), W, H);
    assert!(!meets(p, kb) && !meets(p, bar), "{p:?}");
}

#[test]
fn with_the_keyboard_at_the_top_and_the_bar_at_the_bottom_it_opens_between_them() {
    let (rig, _heard) = placed(BarPlace::Bottom);
    let ([gap, edge], _) = theme();
    let kb = rect(300, edge, 1000, 400);
    let bar = bar_box(&rig, Some(kb), ROOM);
    assert_eq!(bar.y, floor() - edge - room()[1]);
    let p = rig.hub.voice_panel_at(Some(kb), ROOM, W, H);
    assert_eq!(p, Some(fitted(960 - 300, bar.y - gap - 400, 1.0)));
    let p = taken(p.unwrap(), W, H);
    assert!(!meets(p, kb) && !meets(p, bar), "{p:?}");
}

/// Other panels open right above the keyboard, where the bar shows; this one keeps the bar's room even with no bar.
#[test]
fn with_no_bar_it_keeps_the_bars_room_rather_than_open_by_the_keyboard() {
    let rig = Rig::new();
    let heard = heard(&rig);
    shows(&heard, BarPlace::Above, VoiceBar::Hidden);
    let kb = rect(300, 640, 1000, 400);
    let p = rig.hub.voice_panel_at(Some(kb), ROOM, W, H);
    assert_ne!(p, rig.hub.pop_fit(Some(kb), None, W, H));
    let bar = bar_box(&rig, Some(kb), ROOM);
    assert!(!meets(taken(p.unwrap(), W, H), bar), "{p:?} by {bar:?}");
}

/// Edge 6: with the keyboard hidden, the bar goes to its own spot on the main screen, and the panel stays by it.
#[test]
fn with_the_keyboard_hidden_it_stays_by_the_bars_spot_at_the_bottom_or_top_centre() {
    let (([gap, edge], _), [rw, rh]) = (theme(), room());
    let (rig, heard) = placed(BarPlace::Above);
    let bar = bar_box(&rig, None, ROOM);
    let spot = rect((1920 - rw) / 2, floor() - edge - rh, rw, rh);
    assert_eq!(bar, spot, "the bar's own spot");
    let want = Some(fitted(960 - 300, bar.y - gap - 400, 1.0));
    assert_eq!(rig.hub.voice_panel_at(None, ROOM, W, H), want);
    assert_ne!(want, rig.hub.pop_fit(None, None, W, H), "not on the bar");
    for shown in [VoiceBar::Hidden, listening_bar(), VoiceBar::Transcribing] {
        shows(&heard, BarPlace::Above, shown);
        assert_eq!(rig.hub.voice_panel_at(None, ROOM, W, H), want);
    }
    let (rig, _heard) = placed(BarPlace::Top);
    let below = fitted(960 - 300, edge + rh + gap, 1.0);
    assert_eq!(rig.hub.voice_panel_at(None, ROOM, W, H), Some(below));
}

/// Edge 8: a new display scale places it again, the bar's room, the panel and the gaps all at the new scale.
#[test]
fn a_display_scale_change_places_it_again() {
    let rig = Rig::new();
    let kb = rect(300, 900, 1000, 100);
    let before = rig.hub.voice_panel_at(Some(kb), ROOM, W, H);
    let mut screen = main_screen();
    screen.dpi = DPI_150;
    rig.screens.set_areas(vec![screen]);
    let px = |v: f64| physical(v, DPI_150);
    let gap = gaps_at(DPI_150)[0];
    let (left, top) = (kb.x + (kb.w - px(ROOM[0])) / 2, kb.y - gap - px(ROOM[1]));
    let want = fitted(left + (px(ROOM[0]) - px(W)) / 2, top - gap - px(H), 1.0);
    assert_eq!(rig.hub.voice_panel_at(Some(kb), ROOM, W, H), Some(want));
    assert_ne!(before, Some(want));
}

#[test]
fn with_too_little_room_it_shrinks_never_below_the_least_fit_and_stays_on_the_screen() {
    let rig = Rig::new();
    let ([gap, edge], least) = theme();
    let kb = rect(300, 480, 1000, floor() - 480);
    let bar = bar_box(&rig, Some(kb), ROOM);
    let room = bar.y - gap - edge;
    let p = rig.hub.voice_panel_at(Some(kb), ROOM, W, H).unwrap();
    assert!((p.fit - f64::from(room) / H).abs() < 1e-9, "{p:?}");
    assert_eq!(p.y, edge, "shrunk into the room above the bar");
    assert!(!meets(taken(p, W, H), bar));
    let low = rect(300, 340, 1000, floor() - 340);
    let p = rig.hub.voice_panel_at(Some(low), ROOM, W, H).unwrap();
    assert!((p.fit - least).abs() < 1e-9, "{p:?}");
    let t = taken(p, W, H);
    assert!(t.y >= edge && t.y + t.h <= floor() - edge, "{t:?}");
}

#[test]
fn with_no_screen_there_is_no_spot() {
    let rig = Rig::new();
    rig.screens.set_areas(Vec::new());
    let kb = rect(0, 500, 10, 10);
    assert_eq!(rig.hub.voice_panel_at(Some(kb), ROOM, W, H), None);
    assert_eq!(rig.hub.voice_panel_at(None, ROOM, W, H), None);
}
