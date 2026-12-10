//! The `[scroll]` page file against the design's Scroll pad rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach_ends};

/// The design's rows, in order.
const MAIN: &[Expected<'static>] = &[(
    Section::Scroll,
    &["slow", "fast", "limit_s", "stop_at_end", "stop_on_press"],
)];
/// The owner's Hide picks.
const ABSENT: [&str; 4] = ["tick_ms", "check_ms", "read_ms", "edge_px"];

#[test]
fn page_rows_scroll() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, &[], &ABSENT);
    let (low, high) = (*SPEED.start(), *SPEED.end());
    page.assert_reach(&[
        reach_ends("slow", low, high - 1).with("fast", high),
        reach_ends("fast", low + 1, high).with("slow", low),
        reach_ends("limit_s", NO_LIMIT, *LIMIT_S.end()),
    ]);
}
