//! The corner legends' headroom: `legend_2` keeps AA with its corners tucked to the face's very edge, so tucking them
//! closer later is a look call that needs no colour change (P3 note, 2026-10-10).

use super::*;
use crate::Shape;

/// The secondary legend's pairs on a character key, in every state.
const SECOND: &str = "legend_2 on key";

/// `shape` with the corner legends tucked to the face's edge: the whole `corner_px` top and bottom margins are the
/// headroom `legend_2` keeps, measured where the cap reads worst.
fn tucked(shape: &Shape) -> Shape {
    let mut s = shape.clone();
    let [_, _, side] = s.legend.corner_px;
    s.legend.corner_px = [0.0, 0.0, side];
    s
}

/// Each `legend_2` pair of every theme and mode with its corners tucked, as `<view>: <pair> is <n>:1`, and those below
/// AA.
fn second_tucked() -> (Vec<String>, Vec<String>) {
    let t = themes();
    let edge = tucked(&t.shape);
    let (mut all, mut low) = (Vec::new(), Vec::new());
    for (at, v) in views(&t, &SysLook::default()) {
        let v = LookView { shape: &edge, ..v };
        let pairs = drawn(&v, TEST_ROW_PX).into_iter();
        for d in pairs.filter(|d| d.name.starts_with(SECOND)) {
            let line = format!("{at}: {} is {:.2}:1", d.name, d.ratio());
            if d.ratio() < WCAG_AA {
                low.push(line.clone());
            }
            all.push(line);
        }
    }
    (all, low)
}

#[test]
fn legend_2_keeps_aa_with_its_corners_tucked_to_the_face_in_every_theme_and_mode() {
    let (all, low) = second_tucked();
    assert!(!all.is_empty(), "the case this test is for");
    assert!(low.is_empty(), "{low:#?}\nall: {all:#?}");
}

#[test]
fn tucking_moves_only_the_corners_top_and_bottom_margins() {
    let t = themes();
    let edge = tucked(&t.shape);
    let [above, below, _] = edge.legend.corner_px;
    assert!(above <= 0.0 && below <= 0.0, "at the face's edge");
    let mut back = edge.clone();
    back.legend.corner_px[..2].copy_from_slice(&t.shape.legend.corner_px[..2]);
    assert_eq!(back, t.shape, "nothing else moves");
}
