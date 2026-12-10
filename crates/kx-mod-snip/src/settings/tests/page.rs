//! The `[snip]` page file against the design's Snip rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's main row; `snip_panel` opens the Snip panel.
const MAIN: &[Expected<'static>] = &[(Section::Snip, &["snip_panel"])];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(
    Section::Snip,
    &["copied_days", "min_free_mb", "undo_max", "frame_min_px"],
)];
/// The owner's Leave picks, which stay on the Snip panel, Hide picks, and the editor's place the module writes.
const ABSENT: &[&str] = &[
    "keyboard",
    "save_dir",
    "countdown_s",
    "fps",
    "max_min",
    "mic_on",
    "sound_on",
    "countdown_step_s",
    "max_min_step",
    "stroke_max",
    "shot_cap_mb",
    "record_mb",
    "record_start_ms",
    "record_tick_ms",
    "record_end_ms",
    "switch_ms",
    "speed_ms",
    "speed_mb_ms",
    "pick_mb",
    "dialog_min",
    "pick_idle_s",
    "pick_restart_ms",
    "pick_restart_max_ms",
    "encode_ms",
    "encode_mb_ms",
    "encode_idle_s",
    "encode_restart_ms",
    "copy_ms",
    "copy_poll_ms",
    "copy_again",
    "copy_again_ms",
    "note_s",
    "shown_ms",
    "aside_ms",
    "editor",
    "editor_full",
];

#[test]
fn page_rows_snip() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, ABSENT);
    page.assert_reach(&[
        reach("copied_days", &COPIED_DAYS),
        reach("min_free_mb", &RecordAsk::MIN_FREE_MB),
        reach("undo_max", &UNDO_MAX),
        reach("frame_min_px", &FRAME_MIN_PX),
    ]);
}
