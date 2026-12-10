//! Tests of the field's place by its ink in `g7 keyxtend`'s plan: at the designed start edge it passes, at the other
//! edge or with no ink it fails and says so, while the reading order keeps its own result.

use super::fakes::{AR, EN, Log, field, passing, session, shipped};
use super::*;
use crate::p13cfg::Side;

/// The edge across from `side`.
fn other(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// A run over Settings whose field shows `grid`, with everything else passing.
fn run_with(grid: Option<Grid>) -> Value {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    if let Some(grid) = grid {
        s.grid = grid;
    }
    gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs")
}

#[test]
fn ink_at_the_designed_start_edge_passes_and_gives_both_gaps() {
    let v = run_with(None);
    assert_eq!(two(&v, "field_in_place"), (json!(true), json!(true)), "{v}");
    let gaps = v["ink_gaps"].as_array().expect("two gaps");
    let gaps: Vec<u64> = gaps.iter().filter_map(Value::as_u64).collect();
    assert!(matches!(gaps[..], [start, end] if start < end), "{v}");
    assert!(v.get("ink_note").is_none(), "{v}");
}

#[test]
fn ink_at_the_other_edge_fails_the_place_but_not_the_reading_order() {
    let v = run_with(Some(field(Some(other(shipped().field_start)))));
    let failed = (json!(false), json!(false));
    assert_eq!(two(&v, "field_in_place"), failed, "{v}");
    assert_eq!(v["reads_rtl"], json!(true), "{v}");
}

#[test]
fn a_field_with_no_ink_fails_and_says_why() {
    let v = run_with(Some(field(None)));
    let failed = (json!(false), json!(false));
    assert_eq!(two(&v, "field_in_place"), failed, "{v}");
    let said = (v["ink_gaps"].clone(), v["ink_note"].clone());
    assert_eq!(said, (Value::Null, json!(ink::NO_INK)));
}
