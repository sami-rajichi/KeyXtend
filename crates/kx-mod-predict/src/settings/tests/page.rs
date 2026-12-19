//! The `[predict]` page file against the design's Word prediction rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's main rows, in order; `domains` opens the email endings.
const MAIN: &[Expected<'static>] = &[(Section::Predict, &["on", "learn", "chips", "domains"])];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(
    Section::Predict,
    &[
        "min_uses",
        "forget_days",
        "context_words",
        "max_emails",
        "min_start",
    ],
)];
/// The owner's Hide picks.
const ABSENT: [&str; 10] = [
    "max_words",
    "max_chains",
    "learn_weight",
    "learn_ramp",
    "backoff",
    "max_word",
    "read_ms",
    "read_chars",
    "caret_ms",
    "save_s",
];

#[test]
fn page_rows_predict() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[
        reach("chips", &CHIPS),
        reach("min_uses", &MIN_USES),
        reach("forget_days", &FORGET_DAYS),
        reach("context_words", &CONTEXT_WORDS),
        reach("max_emails", &MAX_EMAILS),
        reach("min_start", &MIN_START),
    ]);
}
