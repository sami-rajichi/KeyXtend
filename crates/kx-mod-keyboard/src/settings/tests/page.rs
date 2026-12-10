//! The `[keyboard]` page file against the design's Keyboard and Languages rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach, reach_ends};

/// The design's main rows by section, in order.
const MAIN: &[Expected<'static>] = &[
    (
        Section::Keyboard,
        &[
            "size",
            "reset_size",
            "repeat_delay_ms",
            "repeat_every_ms",
            "bubble_corner",
            "shortcut_pages",
            "side",
        ],
    ),
    (Section::Languages, &["lang_key"]),
];
/// The design's Advanced rows by section, in order.
const ADVANCED: &[Expected<'static>] = &[(Section::Keyboard, &["key_apps", "erase_gap_ms"])];
/// The owner's Hide picks and the place the module writes.
const ABSENT: [&str; 12] = [
    "modifiers",
    "repeat",
    "presets",
    "size_step",
    "size_min",
    "size_max",
    "relabel_ms",
    "text_cap",
    "fill_late_ms",
    "x",
    "y",
    "placed",
];

#[test]
fn page_rows_keyboard() {
    let page = OwnerPage::of(&SPEC);
    let s = KeyboardSettings::from_defaults().unwrap();
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[
        reach_ends("size", s.size_min, s.size_max),
        reach("repeat_delay_ms", &REPEAT_DELAY_MS),
        reach("repeat_every_ms", &REPEAT_EVERY_MS),
        reach("erase_gap_ms", &ERASE_GAP_MS),
    ]);
}
