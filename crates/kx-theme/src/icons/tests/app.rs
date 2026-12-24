//! The app's own icon (P14): both keycaps, the X keycap alone for few pixels, and both with Settings' gear.

use super::*;

#[test]
fn the_app_and_settings_each_have_a_full_and_a_small_drawing() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let got = i.app.named().map(|(role, name)| format!("{role}={name}"));
    let want = [
        "app.full=app",
        "app.small=small",
        "app.gear=settings",
        "app.gear_small=settings-small",
    ];
    assert_eq!(got, want, "the owner's concept 4 (design/icon.html)");
    assert_eq!(i.at("app.gear"), Some("settings"), "xtask finds it so");
}

#[test]
fn the_small_drawing_serves_below_a_size_the_app_and_xtask_share() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    assert_eq!(i.app.small_below, 24, "both keycaps read from 24 px up");
    let t = text().replacen("small_below = 24", "small_below = 0", 1);
    let e = parse(&t).expect_err("no size takes the small drawing");
    assert!(e.contains("app.small_below"), "{e}");
}

#[test]
fn a_bad_app_icon_is_refused_with_where_it_is_used() {
    let t = text().replacen("gear = \"settings\"", "gear = \"Settings\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("app.gear"));
}
