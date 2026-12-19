//! The Settings window on a small work area (P15): its least size, the room it keeps from the work area's edges, and
//! a row's least height, and the rules they keep.

use super::settings::refused;
use super::*;

/// The Settings window's least size, which comes just before its `edge_px`.
const LEAST: &str = "least_px = [640.0, 400.0]";
/// A row's least height.
const SLOT: &str = "slot_least_px = 48.0";

#[test]
fn the_settings_window_fits_small_work_areas_by_its_tokens() {
    let s = load().expect("shape.toml loads").settings;
    assert_eq!(
        (s.least_px, s.edge_px),
        ([640.0, 400.0], 8.0),
        "least, edge"
    );
    assert_eq!(s.page.slot_least_px, 48.0, "a row's least height");
}

#[test]
fn odd_fit_sizes_are_refused_with_their_name() {
    refused(&[
        (LEAST, "least_px = [0.0, 400.0]", "settings.least_px"),
        (LEAST, "least_px = [640.0, 900.0]", "settings.least_px"),
        (SLOT, "slot_least_px = 0.0", "settings.page.slot_least_px"),
        (SLOT, "slot_least_px = 80.0", "settings.page.slot_least_px"),
    ]);
}

#[test]
fn a_room_below_0_is_refused_with_its_name() {
    // Other windows have an `edge_px` too, so the change goes to the first one after the least size.
    let (t, edge) = (text(), "edge_px = 8.0");
    let start = t.find(LEAST).expect(LEAST);
    let at = start + t[start..].find(edge).expect(edge);
    let odd = format!("{}edge_px = -1.0{}", &t[..at], &t[at + edge.len()..]);
    let e = parse(&odd).expect_err("settings.edge_px");
    assert!(e.contains("settings.edge_px"), "{e}");
}
