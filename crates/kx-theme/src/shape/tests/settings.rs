//! The Settings window's sizes (`tokens/settings.toml`, design/settings.css and settings-data.js): its frame, header,
//! icon, header buttons, body and rail, the window icon's sides, and the rules they keep.

use super::*;

#[test]
fn the_settings_window_takes_the_mock_up_sizes() {
    let s = load().expect("shape.toml loads").settings;
    assert_eq!(s.size_px, [880.0, 560.0], "WIN w, h");
    assert_eq!(s.head_px, 46.0, "--hd");
    assert_eq!((s.head_pad_px, s.head_gap_px), ([10.0, 6.0], 6.0), ".wh");
    assert_eq!(s.app_px, 28.0, ".appi");
    assert_eq!((s.title_px, s.title_weight), (13.5, 600), ".wt b");
    assert_eq!(s.button_px, [36.0, 32.0, 16.0], ".ib, .i");
    assert_eq!(s.body_px, [10.0, 10.0], ".wb gap, padding");
    assert_eq!(
        (s.rail_px, s.rail_text_px),
        ([212.0, 3.0, 12.0], 12.5),
        "--rail, .rail gap, .rk"
    );
    assert_eq!(s.icon_px, [16, 22, 24, 32, 48], "each place it shows");
    assert_eq!(s.large_icon_px, 256, "the largest a system asks for");
    assert_eq!(s.rail_icon_px, [16.0, 10.0], ".rk .i, .rk gap");
    assert_eq!(s.rail_bar_px, [3.0, 16.0], "native .rk.on::after");
}

#[test]
fn the_settings_page_takes_the_mock_up_sizes() {
    let p = load().expect("shape.toml loads").settings.page;
    assert_eq!(p.head_px, [44.0, 6.0, 10.0], ".ph");
    assert_eq!(
        (p.slot_px, p.row_px),
        ([74.0, 6.0], [16.0, 12.0, 14.0]),
        "--slot, --sgap, .row"
    );
    assert_eq!(
        (p.label_px, p.label_weight, p.hint_lines),
        ([13.5, 11.5, 3.0], 500, 2),
        ".lb"
    );
    assert_eq!(
        (p.foot_px, p.note_px),
        ([48.0, 8.0, 8.0], [12.0, 15.0, 7.0]),
        ".pf, .note"
    );
    assert_eq!(
        (p.pager_px, p.number_px),
        ([52.0, 40.0, 18.0, 6.0], [64.0, 12.5]),
        ".pgb, .pgn"
    );
    assert_eq!(
        (p.off_hint_share, p.fit_px),
        (0.85, 0.5),
        ".row.off .lb small"
    );
    assert_eq!(p.aside_px, [12.5, 12.0, 2.0], ".intro.dim");
}

#[test]
fn the_settings_controls_take_the_mock_up_sizes() {
    let c = load().expect("shape.toml loads").settings.controls;
    assert_eq!(
        (c.step_px, c.well_px),
        ([42.0, 18.0, 6.0], [116.0, 42.0, 10.0, 2.0]),
        ".stp, .val"
    );
    assert_eq!(
        (c.switch_px, c.track_px),
        ([70.0, 12.5, 10.0], [44.0, 22.0, 1.5, 12.0, 4.0]),
        ".sw, .trk"
    );
    assert_eq!(
        (c.segment_px, c.crowd),
        ([36.0, 14.0, 10.0, 5.0, 12.5, 16.0], 5),
        ".sg, .seg.five"
    );
    assert_eq!(c.go_px, [36.0, 16.0], ".go");
    let chord = ([8.0, 5.0, 12.0], [28.0, 30.0, 8.0, 5.0, 11.5, 13.0]);
    assert_eq!((c.combo_px, c.chord_px), chord, ".ctl, .combo, .kk");
    assert_eq!(
        (c.selector_px, c.selector_weight),
        ([2.0, 2.0, 2.0, 16.0, 3.0, 3.0], 600),
        "native .seg, .kc.on::after"
    );
    assert_eq!(
        (c.pit_px, c.pit_shade),
        ([50.0, 26.0, 6.0, 22.0, 2.0, 4.0, 4.0], 0.12),
        "dolch .trk, .kn"
    );
}

#[test]
fn the_cards_take_the_mock_up_sizes_and_rows() {
    let c = load().expect("shape.toml loads").settings.cards;
    assert_eq!(c.span, 3, ".cards: three slots");
    assert_eq!(
        (c.card_px, c.ring_px),
        ([10.0, 12.0, 7.0, 3.0], 2.0),
        ".cards gap, .tc"
    );
    assert_eq!((c.name_px, c.name_weight), ([14.0, 4.0], 600), ".tc .nm");
    assert_eq!(c.check_px, [22.0, 14.0, 8.0], ".chk");
    assert_eq!(
        (c.mini_px, c.mini_corner),
        ([58.0, 5.0, 3.0], [0.6, 0.3333, 1.5]),
        ".mkb, .mkr"
    );
    assert_eq!(c.lang_key_px, [128.0, 46.0], ".lkc .lkey");
    assert_eq!((c.line_px, c.line_lines), (11.5, 5), ".tc .tg");
    let widths: Vec<f32> = c
        .mini_rows
        .iter()
        .map(|r| r.iter().map(|k| k.w * f32::from(k.n)).sum())
        .collect();
    let keys: Vec<u8> = c
        .mini_rows
        .iter()
        .map(|r| r.iter().map(|k| k.n).sum())
        .collect();
    assert_eq!(keys, [12, 12, 11, 7], "MINI_ROWS");
    for (w, want) in widths.iter().zip([12.6, 12.6, 12.6, 11.9]) {
        assert!((w - want).abs() < 1e-4, "{w} keys wide, not {want}");
    }
    let enter = c.mini_rows[2].last().map(|k| k.fill);
    assert_eq!(enter, Some(MiniFill::Enter), "the accent key");
}

/// An odd card size, and a row's odd note: the shipped text, what replaces it, and the name the refusal gives.
const ODD_CARDS: [(&str, &str, &str); 9] = [
    ("span = 3", "span = 0", "settings.cards.span"),
    (
        "check_px = [22.0, 14.0, 8.0]",
        "check_px = [22.0, 0.0, 8.0]",
        "settings.cards.check_px",
    ),
    (
        "mini_cap = 0.5",
        "mini_cap = 1.5",
        "settings.cards.mini_cap",
    ),
    (
        "{ fill = \"enter\", w = 1.8 }",
        "{ fill = \"enter\", w = -1.8 }",
        "settings.cards.mini_rows",
    ),
    (
        "{ fill = \"key\", w = 1.0, n = 9 }",
        "{ fill = \"key\", w = 1.0, n = 0 }",
        "settings.cards.mini_rows",
    ),
    (
        "lang_key_px = [128.0, 46.0]",
        "lang_key_px = [128.0, 0.0]",
        "settings.cards.lang_key_px",
    ),
    ("line_px = 11.5", "line_px = 0.0", "settings.cards.line_px"),
    (
        "line_lines = 5",
        "line_lines = 0",
        "settings.cards.line_lines",
    ),
    (
        "aside_px = [12.5, 12.0, 2.0]",
        "aside_px = [12.5, -12.0, 2.0]",
        "settings.page.aside_px",
    ),
];

#[test]
fn odd_cards_are_refused_with_their_name() {
    refused(&ODD_CARDS);
    let t = text().replacen("fill = \"enter\"", "fill = \"plate\"", 1);
    assert!(parse(&t).is_err(), "a fill with no skirt");
}

/// An odd page or control size: the shipped text, what replaces it, and the name the refusal gives.
const ODD_PAGE: [(&str, &str, &str); 15] = [
    (
        "off_hint_share = 0.85",
        "off_hint_share = 1.5",
        "settings.page.off_hint_share",
    ),
    ("fit_px = 0.5", "fit_px = -0.5", "settings.page.fit_px"),
    (
        "selector_px = [2.0, 2.0, 2.0, 16.0, 3.0, 3.0]",
        "selector_px = [2.0, 2.0, 2.0, 0.0, 3.0, 3.0]",
        "settings.controls.selector_px",
    ),
    (
        "pit_shade = 0.12",
        "pit_shade = 0.0",
        "settings.controls.pit_shade",
    ),
    (
        "slot_px = [74.0, 6.0]",
        "slot_px = [0.0, 6.0]",
        "settings.page.slot_px",
    ),
    (
        "row_px = [16.0, 12.0, 14.0]",
        "row_px = [16.0, -1.0, 14.0]",
        "settings.page.row_px",
    ),
    (
        "hint_lines = 2",
        "hint_lines = 0",
        "settings.page.hint_lines",
    ),
    (
        "number_weight = 600",
        "number_weight = 50",
        "settings.page.number_weight",
    ),
    (
        "centre_px = 1.0",
        "centre_px = nan",
        "settings.page.centre_px",
    ),
    (
        "step_px = [42.0, 18.0, 6.0]",
        "step_px = [42.0, 0.0, 6.0]",
        "settings.controls.step_px",
    ),
    ("crowd = 5", "crowd = 0", "settings.controls.crowd"),
    (
        "go_px = [36.0, 16.0]",
        "go_px = [36.0, -16.0]",
        "settings.controls.go_px",
    ),
    (
        "combo_px = [8.0, 5.0, 12.0]",
        "combo_px = [8.0, -5.0, 12.0]",
        "settings.controls.combo_px",
    ),
    (
        "chord_px = [28.0, 30.0, 8.0, 5.0, 11.5, 13.0]",
        "chord_px = [28.0, 30.0, 8.0, 5.0, 11.5, 0.0]",
        "settings.controls.chord_px",
    ),
    (
        "rail_icon_px = [16.0, 10.0]",
        "rail_icon_px = [0.0, 10.0]",
        "settings.rail_icon_px",
    ),
];

/// Each case's text, changed, is refused with its name.
pub(super) fn refused(cases: &[(&str, &str, &str)]) {
    for &(from, to, name) in cases {
        let t = text();
        assert!(t.contains(from), "{from}");
        let e = parse(&t.replacen(from, to, 1)).expect_err(name);
        assert!(e.contains(name), "{e}");
    }
}

#[test]
fn an_odd_settings_page_or_control_size_is_refused_with_its_name() {
    refused(&ODD_PAGE);
}

#[test]
fn an_odd_settings_size_is_refused_with_its_name() {
    let cases = [
        (
            "size_px = [880.0, 560.0]",
            "size_px = [0.0, 560.0]",
            "settings.size_px",
        ),
        ("head_px = 46.0", "head_px = -1.0", "settings.head_px"),
        ("app_px = 28.0", "app_px = 0.0", "settings.app_px"),
        (
            "button_px = [36.0, 32.0, 16.0]",
            "button_px = [36.0, 0.0, 16.0]",
            "settings.button_px",
        ),
        (
            "rail_px = [212.0, 3.0, 12.0]",
            "rail_px = [212.0, -3.0, 12.0]",
            "settings.rail_px",
        ),
        (
            "head_gap_px = 6.0",
            "head_gap_px = nan",
            "settings.head_gap_px",
        ),
        (
            "title_px = 13.5\ntitle_weight = 600",
            "title_px = 13.5\ntitle_weight = 950",
            "settings.title_weight",
        ),
        ("[16, 22, 24, 32, 48]", "[]", "settings.icon_px"),
        ("[16, 22, 24, 32, 48]", "[0, 16]", "settings.icon_px"),
        ("[16, 22, 24, 32, 48]", "[16, 24, 22]", "settings.icon_px"),
        ("icon_px = 256", "icon_px = 48", "settings.icon_px"),
    ];
    refused(&cases);
}
