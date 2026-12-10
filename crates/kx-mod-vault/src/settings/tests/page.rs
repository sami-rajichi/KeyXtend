//! The `[vault]` page file against the design's Quick-fill rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's main rows, in order; `backup` opens the Backup page.
const MAIN: &[Expected<'static>] = &[(Section::Quickfill, &["backup", "make_chars"])];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(
    Section::Quickfill,
    &[
        "check_days",
        "later_h",
        "box_min_chars",
        "tab_gap_ms",
        "max_entries",
        "max_fields",
        "field_chars",
    ],
)];
/// The owner's Hide picks, and the memory checks switch, which stays on the Backup page.
const ABSENT: [&str; 11] = [
    "memory_checks",
    "box_delay_ms",
    "check_tries",
    "box_mb",
    "box_work",
    "vault_ms",
    "worker_idle_s",
    "restart_ms",
    "restart_max_ms",
    "paste_wait_ms",
    "place_check_s",
];

#[test]
fn page_rows_vault() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    let shortest = *FIELD_CHARS.start();
    page.assert_reach(&[
        reach("make_chars", &MAKE_CHARS),
        reach("later_h", &LATER_H),
        reach("box_min_chars", &BOX_MIN_CHARS),
        reach("tab_gap_ms", &TAB_GAP_MS),
        reach("max_entries", &MAX_ENTRIES),
        reach("max_fields", &MAX_FIELDS),
        reach("field_chars", &FIELD_CHARS).with("make_chars", shortest),
    ]);
}
