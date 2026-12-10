//! The `[clipboard]` page file against the design's Clipboard history rows and the owner's review.

use super::*;
use kx_module_api::page::{Choices, Control, Section};
use kx_test_support::page::{Expected, OwnerPage, reach};
use toml::Value;

/// The design's main rows, in order.
const MAIN: &[Expected<'static>] = &[(
    Section::Clipboard,
    &["keep_days", "media_days", "max_entries", "history_key"],
)];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(
    Section::Clipboard,
    &[
        "max_mb",
        "min_free_mb",
        "max_entry_mb",
        "clear_follow_s",
        "join_breaks",
        "join_rule",
        "title_chars",
        "preview_chars",
        "thumb_px",
    ],
)];
/// The owner's Hide picks.
const ABSENT: [&str; 18] = [
    "skip_apps",
    "search_chars",
    "preview_px",
    "max_pixels",
    "paste_gap_ms",
    "paste_wait_ms",
    "back_chars",
    "check_ms",
    "take_wait_ms",
    "media_ms",
    "worker_idle_s",
    "worker_mb",
    "restart_ms",
    "restart_max_ms",
    "open_ms",
    "poll_ms",
    "queue_copies",
    "save_ms",
];
/// The separator lines between joined texts (ADR-0034): none, dashes or stars.
const SEPARATORS: [&str; 3] = ["", "---", "* * *"];

#[test]
fn page_rows_clipboard() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[
        reach("keep_days", &KEEP_DAYS),
        reach("media_days", &KEEP_DAYS),
        reach("max_entries", &MAX_ENTRIES),
        reach("max_mb", &MAX_MB),
        reach("min_free_mb", &MIN_FREE_MB),
        reach("max_entry_mb", &MAX_ENTRY_MB),
        reach("clear_follow_s", &CLEAR_FOLLOW_S),
        reach("join_breaks", &JOIN_BREAKS),
        reach("title_chars", &TITLE_CHARS),
        reach("preview_chars", &PREVIEW_CHARS),
        reach("thumb_px", &THUMB_PX),
    ]);
}

#[test]
fn page_rows_clipboard_offers_separator_lines() {
    let page = OwnerPage::of(&SPEC);
    let lines: Vec<Value> = SEPARATORS.iter().map(|s| Value::from(*s)).collect();
    let control = &page.row("join_rule").control;
    let listed = matches!(control, Control::Choice(Choices::Listed(c)) if *c == lines);
    assert!(listed, "{control:?}");
}
