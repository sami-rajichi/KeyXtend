//! Where a bar grown past its room moves the Voice panel (spec §3.4): off the bar by the overlap, its size kept, up
//! while it sits above the bar's middle, else down; never past the work area's edge gap or over the keyboard.

use super::{floor, meets, rect, theme};
use crate::{Rig, main_screen};
use kx_module_api::ports::{Point, Rect};
use proptest::prelude::*;

/// Cases the property tries.
const CASES: u32 = 256;

/// Where the hub moves `pane` off `bar` by keyboard `kb`, as the box it then takes.
fn off(rig: &Rig, kb: Option<Rect>, bar: Rect, pane: Rect) -> Option<Rect> {
    let at = rig.hub.voice_panel_off(kb, bar, pane)?;
    assert_eq!(at.x, pane.x, "it only moves up or down");
    Some(rect(at.x, at.y, pane.w, pane.h))
}

#[test]
fn a_bar_grown_over_the_panel_moves_it_up_off_the_bar_with_its_size_kept() {
    let rig = Rig::new();
    let gap = theme().0[0];
    let kb = rect(300, 640, 1000, 400);
    let (pane, bar) = (rect(500, 100, 600, 400), rect(475, 450, 650, 180));
    let want = Point {
        x: 500,
        y: 450 - gap - 400,
    };
    assert_eq!(rig.hub.voice_panel_off(Some(kb), bar, pane), Some(want));
}

#[test]
fn it_never_moves_past_the_work_areas_edge_gap() {
    let rig = Rig::new();
    let ([gap, edge], _) = theme();
    let pane = rect(500, edge + 20, 600, 400);
    let bar = rect(475, pane.y + 400 - 50, 650, 180);
    assert_eq!(off(&rig, None, bar, pane).map(|p| p.y), Some(edge));
    let top = rect(500, edge, 600, 400);
    assert_eq!(off(&rig, None, bar, top), None, "already at the edge");
    assert!(bar.y - gap - 400 < edge, "the bar asked for more");
}

/// A panel fitted between a bar at the top of the screen and the keyboard stops the gap above the keys.
#[test]
fn between_a_top_bar_and_the_keyboard_it_stops_at_the_keyboard() {
    let rig = Rig::new();
    let ([gap, edge], _) = theme();
    let kb = rect(300, 600, 1000, floor() - 600);
    let (pane, bar) = (rect(660, 120, 600, 400), rect(635, edge, 650, 300));
    let moved = off(&rig, Some(kb), bar, pane).expect("it moves down");
    assert_eq!(moved.y, kb.y - gap - 400);
    assert!(!meets(moved, kb), "{moved:?}");
}

/// A panel between a keyboard at the top of the screen and a bar at the bottom stops the gap below the keys.
#[test]
fn between_a_top_keyboard_and_a_bottom_bar_it_stops_at_the_keyboard() {
    let rig = Rig::new();
    let ([gap, edge], _) = theme();
    let kb = rect(300, edge, 1000, 400);
    let (pane, bar) = (
        rect(660, 420, 600, 300),
        rect(635, 600, 650, floor() - edge - 600),
    );
    let moved = off(&rig, Some(kb), bar, pane).expect("it moves up");
    assert_eq!(moved.y, kb.y + kb.h + gap);
    assert!(!meets(moved, kb), "{moved:?}");
}

#[test]
fn a_bar_beside_it_or_the_gap_clear_of_it_moves_nothing() {
    let rig = Rig::new();
    let gap = theme().0[0];
    let pane = rect(100, 100, 600, 400);
    assert_eq!(
        off(&rig, None, rect(700, 300, 650, 180), pane),
        None,
        "beside it"
    );
    assert_eq!(
        off(&rig, None, rect(75, 500 + gap, 650, 96), pane),
        None,
        "the gap below it"
    );
}

#[test]
fn over_the_keyboard_already_it_stays() {
    let rig = Rig::new();
    let kb = rect(300, 400, 1000, 400);
    let (pane, bar) = (rect(500, 300, 600, 400), rect(475, 650, 650, 96));
    assert_eq!(off(&rig, Some(kb), bar, pane), None);
}

#[test]
fn with_no_screen_it_stays() {
    let rig = Rig::new();
    rig.screens.set_areas(Vec::new());
    let (pane, bar) = (rect(500, 100, 600, 400), rect(475, 450, 650, 180));
    assert_eq!(off(&rig, None, bar, pane), None);
}

/// A box wholly on the main screen, at least 1 by 1.
fn boxed() -> impl Strategy<Value = Rect> {
    let s = main_screen().rect;
    (0..s.w, 0..s.h)
        .prop_flat_map(move |(x, y)| (Just(x), Just(y), 1..=s.w - x, 1..=s.h - y))
        .prop_map(|(x, y, w, h)| Rect { x, y, w, h })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// For any keyboard, bar and panel, a move goes away from the bar's middle, keeps the panel inside the work area's
    /// edge gap when it was, and never puts it over the keyboard.
    #[test]
    fn a_move_goes_away_from_the_bar_and_never_over_the_keyboard_or_off_the_screen(
        kb in prop::option::of(boxed()),
        bar in boxed(),
        pane in boxed(),
    ) {
        let rig = Rig::new();
        let Some(moved) = off(&rig, kb, bar, pane) else {
            return Ok(());
        };
        let up = 2 * pane.y + pane.h <= 2 * bar.y + bar.h;
        prop_assert!(if up { moved.y < pane.y } else { moved.y > pane.y }, "{moved:?} from {pane:?}");
        prop_assert!(kb.is_none_or(|k| !meets(moved, k)), "{moved:?} over {kb:?}");
        let edge = theme().0[1];
        let on = |r: Rect| r.y >= edge && r.y + r.h <= floor() - edge;
        prop_assert!(!on(pane) || on(moved), "{moved:?} from {pane:?}");
    }
}
