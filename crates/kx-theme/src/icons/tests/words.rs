//! The chip lane's icons and its menu's.

use super::*;

#[test]
fn the_chip_lane_and_its_menu_show_the_controllers_icons() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let w = &i.words;
    let got = [
        &w.domain, &w.email, &w.saved, &w.more, &w.undo, &w.locked, &w.fill, &w.menu, &w.forget,
        &w.pause, &w.resume, &w.power, &w.cancel,
    ];
    let want = [
        "at-sign",
        "at-sign",
        "key-round",
        "chevron-right",
        "undo-2",
        "lock",
        "key-round",
        "square-menu",
        "eraser",
        "eye-off",
        "eye",
        "power",
        "x",
    ];
    assert_eq!(got.map(String::as_str), want);
    assert!(i.named().contains(&("words.menu".into(), "square-menu")));
    let fill = ("words.fill".into(), "key-round");
    assert!(i.named().contains(&fill), "the Quick-fill chip");
}

#[test]
fn a_bad_words_icon_is_refused_with_where_it_is_used() {
    let t = text().replacen("forget = \"eraser\"", "forget = \"Eraser\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("words.forget"));
}
