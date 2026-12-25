//! Arrange shortcuts' tiles, Keyboard parts' preview, the lists and Translate into (`[settings.tiles]`,
//! `[settings.preview]`, `[settings.lists]`, `[settings.langs]`): the mock-up's sizes, twelve tiles a page, and the
//! sizes the check refuses.

use super::*;

#[test]
fn translate_into_takes_the_mock_up_sizes() {
    let g = load().expect("shape.toml loads").settings.langs;
    assert_eq!(g.band_px, [96.0, 18.0, 16.0, 150.0], ".band, .band .lb");
    assert_eq!(g.strip_px, [34.0, 22.0], ".strip .kc, .strip margin-top");
    assert_eq!(
        g.tip_px,
        [5.0, 9.0, 4.0, 11.5, 8.0, 5.0, 14.0],
        ".tipb, ::after"
    );
    assert_eq!(
        (g.code_px, g.code_weight),
        ([40.0, 26.0, 6.0, 6.0, 12.0], 600),
        ".code"
    );
    assert_eq!((g.own_px, g.own_weight), ([2.0, 8.0, 10.5], 600), ".own");
    assert_eq!(g.tick_px, 16.0, ".lrow .tick .i");
}

#[test]
fn a_translate_into_size_of_0_or_an_odd_weight_is_refused() {
    let base = load().expect("shape.toml loads").settings;
    let mut s = base.clone();
    s.langs.code_px[4] = 0.0;
    assert!(s.check().unwrap_err().contains("settings.langs.code_px"));
    let mut s = base.clone();
    s.langs.tip_px[4] = -1.0;
    assert!(s.check().unwrap_err().contains("settings.langs.tip_px"));
    let mut s = base.clone();
    s.langs.tick_px = 0.0;
    assert!(s.check().unwrap_err().contains("settings.langs.tick_px"));
    let mut s = base;
    s.langs.own_weight = 950;
    assert!(s.check().unwrap_err().contains("settings.langs.own_weight"));
}

#[test]
fn the_lists_take_the_mock_up_sizes() {
    let l = load().expect("shape.toml loads").settings.lists;
    assert_eq!(
        l.row_px,
        [54.0, 5.0, 12.0, 12.0],
        ".llist .lrow, .llist gap"
    );
    assert_eq!(l.tile_px, [44.0, 34.0, 6.0, 18.0], ".tile");
    assert_eq!(l.tick_px, [24.0, 6.0, 1.5, 14.0], ".ck");
    assert_eq!(l.remove_px, [34.0, 9.0, 12.0, 6.0, 12.0, 16.0], ".rm");
    assert_eq!(l.line_px, [18.0, 12.0], ".lineview");
    assert_eq!(l.field_px, [56.0, 14.0, 4.0, 17.0, 2.0], ".fld, .caret");
    assert_eq!(
        (l.check_px, l.check_weight),
        ([13.0, 8.0, 16.0, 6.0, 12.0], 500),
        ".chkline"
    );
    assert_eq!(l.hint_px, [12.0, 8.0, 16.0], ".hintline");
    assert_eq!(
        (l.status_px, l.status_weight),
        ([11.5, 6.0, 13.0, 3.0, 9.0], 600),
        ".stat"
    );
    assert_eq!(l.retry_px, [42.0, 10.0, 12.0, 6.0, 12.0, 16.0, 4.0], ".rst");
}

#[test]
fn a_list_size_of_0_or_an_odd_weight_is_refused() {
    let base = load().expect("shape.toml loads").settings;
    let mut s = base.clone();
    s.lists.tile_px[3] = 0.0;
    assert!(s.check().unwrap_err().contains("settings.lists.tile_px"));
    let mut s = base.clone();
    s.lists.row_px[1] = -1.0;
    assert!(s.check().unwrap_err().contains("settings.lists.row_px"));
    let mut s = base;
    s.lists.status_weight = 50;
    assert!(
        s.check()
            .unwrap_err()
            .contains("settings.lists.status_weight")
    );
}

#[test]
fn the_tiles_take_the_mock_up_sizes_and_twelve_fill_a_page() {
    let t = load().expect("shape.toml loads").settings.tiles;
    assert_eq!(
        (t.grid, t.per_page()),
        ([4, 3], 12),
        ".grid; settings-data.js TILES"
    );
    assert_eq!(
        (t.gap_px, t.tile_px),
        (8.0, [8.0, 8.0, 20.0, 12.5]),
        ".grid gap, .stl"
    );
    assert_eq!(
        (t.badge_px, t.badge_weight),
        ([22.0, 6.0, 12.0, 6.0], 600),
        ".nb"
    );
    assert_eq!(
        (t.intro_px, t.intro_weight),
        ([12.5, 16.0, 8.0], 600),
        ".intro.ok"
    );
    assert_eq!(t.action_px, [40.0, 12.0, 16.0, 7.0, 12.5, 16.0], ".abtn");
}

#[test]
fn the_preview_takes_the_mock_up_sizes() {
    let p = load().expect("shape.toml loads").settings.preview;
    assert_eq!(
        (p.row_px, p.panel_px),
        (56.0, [6.0, 10.0, 14.0]),
        ".row.short, .pv"
    );
    assert_eq!(p.mini_px, [520.0, 5.0, 6.0, 7.0, 7.0], ".mini");
    assert_eq!(p.bar_px, [22.0, 3.0, 22.0, 20.0, 4.0, 13.0], ".mtop, .tb");
    assert_eq!((p.size_px, p.size_weight), ([18.0, 10.5, 2.0], 600), ".sml");
    assert_eq!(p.chip_px, [18.0, 8.0, 4.0, 10.5], ".mch span");
    assert_eq!(
        (p.body_px, p.keys, p.side_keys),
        ([40.0, 6.0, 2.0, 3.0], [14, 3], [3, 3]),
        ".mbody, .mmain, .mside"
    );
    assert_eq!(
        (p.side_px, p.corner_px),
        ([64.0, 2.0, 5.0, 1.5, 1.0], [18.0, 7.0, 11.0]),
        ".mside, .mcorner"
    );
    assert_eq!(p.note_px, [11.5, 12.0], ".pvn");
}

#[test]
fn an_empty_grid_a_bare_block_or_a_size_of_0_is_refused() {
    let base = load().expect("shape.toml loads").settings;
    let mut s = base.clone();
    s.tiles.grid = [4, 0];
    assert!(s.check().unwrap_err().contains("settings.tiles.grid"));
    let mut s = base.clone();
    s.tiles.badge_px[0] = 0.0;
    assert!(s.check().unwrap_err().contains("settings.tiles.badge_px"));
    let mut s = base.clone();
    s.preview.side_keys = [0, 3];
    assert!(s.check().unwrap_err().contains("settings.preview"));
    let mut s = base;
    s.preview.chip_px[1] = -1.0;
    assert!(s.check().unwrap_err().contains("settings.preview.chip_px"));
}

#[test]
fn the_about_card_draws_the_apps_icon_and_name_larger_than_a_rows() {
    let mut s = load().expect("shape.toml loads").settings;
    let about = &s.about;
    assert!(about.app_px > s.lists.tile_px[0], "the icon over a tile");
    assert!(about.name_px > s.page.label_px[0], "the name over a label");
    assert!(
        about.app_px <= s.page.slot_least_px,
        "the icon fits the least row"
    );
    s.about.app_px = 0.0;
    assert!(s.check().unwrap_err().contains("settings.about.app_px"));
    let mut s = load().expect("shape.toml loads").settings;
    s.about.name_weight = 950;
    assert!(
        s.check()
            .unwrap_err()
            .contains("settings.about.name_weight")
    );
}
