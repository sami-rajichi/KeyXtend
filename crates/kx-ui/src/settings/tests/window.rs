//! The keys the Settings window adds (P13): the write pause, the effect switches, the top bar's hidden parts, the
//! guard's lift-back cap and the window's place.

use super::*;

/// `ids` as a TOML list of strings.
fn list(ids: &[&str]) -> Value {
    Value::Array(ids.iter().map(|id| Value::from(*id)).collect())
}

/// Asserts `key` takes both ends of `range` and refuses one past each.
fn takes_only<T: Copy + Into<i64>>(key: &str, range: &RangeInclusive<T>) {
    let (low, high) = ((*range.start()).into(), (*range.end()).into());
    assert_eq!(validate_as::<UiSettings>(&with(key, low)), Ok(()), "{key}");
    assert_eq!(validate_as::<UiSettings>(&with(key, high)), Ok(()), "{key}");
    assert!(invalid(&with(key, low - 1)), "{key} below");
    assert!(invalid(&with(key, high + 1)), "{key} above");
}

#[test]
fn the_window_keys_default_to_the_plan_values() {
    let s = UiSettings::from_defaults().unwrap();
    assert_eq!(s.apply_ms, 400);
    assert!(s.hold_ring && s.mode_badge && s.tips);
    assert!(s.bar_hide.is_empty());
    assert_eq!((s.lift_max, s.lift_window_s), (30, 60));
    assert_eq!(
        (s.settings_x, s.settings_y, s.settings_placed),
        (0, 0, false)
    );
}

#[test]
fn the_write_pause_and_the_lift_cap_stay_in_their_ranges() {
    takes_only("apply_ms", &APPLY_MS);
    takes_only("lift_max", &LIFT_MAX);
    takes_only("lift_window_s", &LIFT_WINDOW_S);
    takes_only("open_apps", &OPEN_APPS);
    let s = UiSettings::from_defaults().unwrap();
    assert!(APPLY_MS.contains(&s.apply_ms) && OPEN_APPS.contains(&s.open_apps));
    assert!(LIFT_MAX.contains(&s.lift_max) && LIFT_WINDOW_S.contains(&s.lift_window_s));
}

#[test]
fn the_open_apps_icon_waits_stay_in_their_ranges() {
    takes_only("app_icon_wait_ms", &APP_ICON_WAIT_MS);
    takes_only("app_list_wait_ms", &APP_LIST_WAIT_MS);
    let s = UiSettings::from_defaults().unwrap();
    assert_eq!((s.app_icon_wait_ms, s.app_list_wait_ms), (50, 500));
}

#[test]
fn the_effect_switches_are_flags() {
    for key in ["hold_ring", "mode_badge", "tips"] {
        assert_eq!(
            validate_as::<UiSettings>(&with(key, false)),
            Ok(()),
            "{key}"
        );
        assert!(unparsed(&with(key, "off")), "{key}");
    }
}

#[test]
fn the_top_bar_hides_only_known_parts_each_once() {
    let all = ["sizes", "mode", "word_menu"];
    let s: UiSettings = parse_as(&with("bar_hide", list(&all))).unwrap();
    assert_eq!(
        s.bar_hide,
        [BarPart::Sizes, BarPart::Mode, BarPart::WordMenu]
    );
    assert!(
        unparsed(&with("bar_hide", list(&["palette"]))),
        "unknown id"
    );
    assert!(
        invalid(&with("bar_hide", list(&["mode", "mode"]))),
        "repeated id"
    );
}

/// The parts beside the chip lane free one chip each; the light or dark button sits past them.
#[test]
fn each_hidden_part_beside_the_lane_frees_one_chip() {
    assert_eq!(
        BarPart::ALL,
        [BarPart::Sizes, BarPart::Mode, BarPart::WordMenu]
    );
    assert_eq!(freed(&[]), 0);
    assert_eq!(freed(&[BarPart::Mode]), 0);
    assert_eq!(freed(&[BarPart::WordMenu]), 1);
    assert_eq!(freed(&BarPart::ALL), 2);
    let s: UiSettings = parse_as(&with(BAR_HIDE, list(&["word_menu"]))).unwrap();
    assert_eq!(s.bar_hide, [BarPart::WordMenu], "the key is the setting's");
}

#[test]
fn the_settings_window_place_holds_only_once_placed() {
    let mut t = with("settings_x", -40);
    t.insert("settings_y".into(), 120.into());
    let s: UiSettings = parse_as(&t).unwrap();
    assert_eq!(
        s.settings_place(),
        None,
        "not placed: centred on the keyboard's screen"
    );
    t.insert("settings_placed".into(), true.into());
    let s: UiSettings = parse_as(&t).unwrap();
    assert_eq!(s.settings_place(), Some(Point { x: -40, y: 120 }));
}

#[test]
fn a_move_changes_only_the_window_place_keys() {
    let before = UiSettings::from_defaults().unwrap();
    let mut after = before.clone();
    after.place_settings(Point { x: -40, y: 120 });
    assert_eq!(after.settings_place(), Some(Point { x: -40, y: 120 }));
    let mut want = Table::new();
    want.insert("settings_x".into(), (-40).into());
    want.insert("settings_y".into(), 120.into());
    want.insert("settings_placed".into(), true.into());
    let named: Vec<&str> = want.keys().map(String::as_str).collect();
    assert_eq!(named, PLACE_KEYS, "a refused move logs these");
    assert_eq!(after.changes_from(&before).unwrap(), want);
    assert!(
        before.changes_from(&before).unwrap().is_empty(),
        "nothing moved"
    );
}

/// TOML holds no whole number past `i64`, so such a value is an error, never an empty change that saves nothing.
#[test]
fn a_value_toml_cannot_hold_is_an_error_never_an_empty_change() {
    let before = UiSettings::from_defaults().unwrap();
    let mut after = before.clone();
    after.tip_ms = u64::MAX;
    assert!(after.changes_from(&before).is_err());
    assert!(before.changes_from(&after).is_err(), "the old side too");
}
