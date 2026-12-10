//! The give-back waits after the clipboard panel, the Settings window and Snip's windows go (ADR-0023): their default,
//! their shared range, and a value past it or of another kind refused; Settings keeps them off its pages, as the other
//! tuning keys.

use super::*;

/// The keys under test.
const KEYS: [&str; 3] = [
    "clip_give_back_ms",
    "settings_give_back_ms",
    "snip_give_back_ms",
];

#[test]
fn the_memory_goes_back_two_seconds_after_the_panel_settings_or_a_snip_closes() {
    let s = UiSettings::from_defaults().unwrap();
    for ms in [
        s.clip_give_back_ms,
        s.settings_give_back_ms,
        s.snip_give_back_ms,
    ] {
        assert_eq!(ms, 2_000);
        assert!(GIVE_BACK_MS.contains(&ms));
    }
}

#[test]
fn each_give_back_wait_stays_in_its_range() {
    let low = i64::try_from(*GIVE_BACK_MS.start()).unwrap();
    let high = i64::try_from(*GIVE_BACK_MS.end()).unwrap();
    for key in KEYS {
        for edge in [low, high] {
            assert_eq!(
                validate_as::<UiSettings>(&with(key, edge)),
                Ok(()),
                "{key} {edge}"
            );
        }
        assert!(invalid(&with(key, low - 1)), "{key} below");
        assert!(invalid(&with(key, high + 1)), "{key} above");
        assert!(unparsed(&with(key, -1)), "{key}");
        assert!(unparsed(&with(key, "soon")), "{key}");
    }
}
