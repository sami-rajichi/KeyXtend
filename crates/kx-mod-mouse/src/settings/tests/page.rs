//! The `[mouse]` page file against the design's Mouse assist row and the owner's review.

use super::*;
use kx_module_api::page::{Control, Section, Walk};
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's row.
const MAIN: &[Expected<'static>] = &[(Section::Mouse, &["hold_ms"])];
/// The owner's Hide picks, and Right-click mode, which stays on its own key.
const ABSENT: [&str; 6] = [
    "still_px",
    "ring_after_ms",
    "rclick",
    "health_ms",
    "health_slack_ms",
    "echo_ms",
];

#[test]
fn page_rows_mouse() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, &[], &ABSENT);
    page.assert_reach(&[reach("hold_ms", &HOLD_MS)]);
}

/// The page's step for the hold time is its one home (spec §5.1's 0.1 s), so the range's ends and the default sit on
/// its grid and every value the row shows reads as whole tenths of a second.
#[test]
fn the_holds_ends_and_default_sit_on_the_pages_step() {
    let page = OwnerPage::of(&SPEC);
    let Control::Number {
        walk: Walk::Step(step),
        ..
    } = &page.row("hold_ms").control
    else {
        panic!("hold_ms steps by a fixed amount");
    };
    let step = step.as_integer().expect("a whole number of ms");
    let held = MouseSettings::from_defaults()
        .expect("the defaults")
        .hold_ms;
    for at in [*HOLD_MS.start(), *HOLD_MS.end(), held] {
        assert_eq!(i64::from(at) % step, 0, "{at} ms is off the {step} ms step");
    }
}
