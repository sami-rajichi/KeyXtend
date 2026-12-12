//! The `[voice]` page file against the design's Voice typing rows and the owner's review.

use super::*;
use kx_module_api::page::Section;
use kx_module_api::ports::{CloudAsk, JobLimits, SpeechAsk};
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's main rows, in order; `voice_panel` opens the Voice panel.
const MAIN: &[Expected<'static>] = &[(Section::Voice, &["on", "voice_panel"])];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(
    Section::Voice,
    &[
        "ask_ms",
        "load_s",
        "warm_s",
        "net_wait_s",
        "net_tries",
        "piece_s",
        "pad_ms",
        "history_join",
    ],
)];
/// The owner's Leave picks, which stay on the Voice panel, and Hide picks.
const ABSENT: &[&str] = &[
    "cloud",
    "services",
    "parked",
    "picks",
    "models_dir",
    "device",
    "insert",
    "place",
    "sounds",
    "type_suffix",
    "type_gap_ms",
    "silence_stop",
    "silence_stop_s",
    "nothing_s",
    "record_max_s",
    "done_ms",
    "debounce_ms",
    "wave_ms",
    "idle_min",
    "threads",
    "history",
    "history_max",
    "keep_voice",
    "voice_max_mb",
    "min_free_mb",
    "card_margin_mb",
    "card_gain",
    "card_diff",
    "level_hz",
    "paste_ms",
    "take_ms",
    "job_mb",
    "piece_wait_s",
    "stall_s",
    "restart_ms",
    "restart_max_ms",
    "read_ms",
    "copy_ms",
    "copy_poll_ms",
    "facts_days",
    "find_max",
];

#[test]
fn page_rows_voice() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, ABSENT);
    page.assert_reach(&[
        reach("ask_ms", &JobLimits::ASK_MS),
        reach("load_s", &JobLimits::LOAD_S),
        reach("warm_s", &JobLimits::WARM_S),
        reach("net_wait_s", &CloudAsk::WAIT_S),
        reach("net_tries", &CloudAsk::TRIES),
        reach("piece_s", &SpeechAsk::PIECE_S),
        reach("pad_ms", &SpeechAsk::PAD_MS),
    ]);
}
