//! The `[kernel]` page file against the design's Features and system rows and the owner's review.

use super::*;
use kx_module_api::page::{Choices, Control, Section};
use kx_test_support::page::{Expected, OwnerPage, reach_ends};
use toml::Value;

/// The design's main rows, in order; `features` opens the Features page, and `quit` quits on every system (P15).
const MAIN: &[Expected<'static>] = &[(Section::System, &["features", "settings_folder", "quit"])];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(Section::System, &["log_level", "log_max_mb"])];
/// The switched-off list, which is the Features page's, and the kept copies, the owner's Hide pick.
const ABSENT: [&str; 2] = ["disabled", "kept_copies"];

#[test]
fn page_rows_kernel() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[reach_ends("log_max_mb", MIN_LOG_MB, MAX_LOG_MB)]);
}

#[test]
fn page_rows_kernel_list_every_log_level_in_order() {
    let page = OwnerPage::of(&SPEC);
    let levels: Vec<Value> = LOG_LEVELS.iter().map(|l| Value::from(*l)).collect();
    let control = &page.row("log_level").control;
    let listed = matches!(control, Control::Choice(Choices::Listed(c)) if *c == levels);
    assert!(listed, "{control:?}");
}
