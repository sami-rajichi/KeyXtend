//! The `[ui]` page file against the design's Look and Sounds and effects rows, the owner's review, and the simple
//! way's switch on Features and system's Advanced page (P14).

use super::*;
use kx_module_api::page::Section;
use kx_test_support::page::{Expected, OwnerPage, reach};

/// The design's main rows by section, in order.
const MAIN: &[Expected<'static>] = &[
    (Section::Look, &["theme", "mode"]),
    (
        Section::Sounds,
        &[
            "sound_volume",
            "sound_key",
            "sound_rclick",
            "sound_pick",
            "sound_drop",
            "hold_ring",
        ],
    ),
];
/// The design's Advanced rows by section, in order.
const ADVANCED: &[Expected<'static>] = &[
    (Section::Look, &["software_drawing"]),
    (Section::Sounds, &["mode_badge", "tips"]),
    (Section::System, &["simple_note"]),
];
/// The owner's Hide picks, and the keys the window keeps off its pages (the parts page, the window and the guard).
const ABSENT: [&str; 41] = [
    "follow_accent",
    "backdrop",
    "reduced_motion",
    "tip_ms",
    "pointer_gone_ms",
    "page_rows",
    "open_apps",
    "app_icon_wait_ms",
    "app_list_wait_ms",
    "min_contrast",
    "sound_idle_ms",
    "language",
    "poll_ms",
    "guard_delay_ms",
    "guard_tries",
    "send_tries",
    "send_wait_ms",
    "end_wait_ms",
    "kill_wait_ms",
    "start_wait_ms",
    "tray_grace_ms",
    "device_rebuilds",
    "device_retry_ms",
    "frame_latency",
    "vblank_updates",
    "present_vsync",
    "update_idle_ms",
    "buffer_pool_bytes",
    "clip_give_back_ms",
    "settings_give_back_ms",
    "snip_give_back_ms",
    "press_frame",
    "press_frame_ms",
    "frame_log",
    "bar_hide",
    "apply_ms",
    "lift_max",
    "lift_window_s",
    "settings_x",
    "settings_y",
    "settings_placed",
];

#[test]
fn page_rows_ui() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[reach("sound_volume", &SOUND_VOLUME)]);
}
