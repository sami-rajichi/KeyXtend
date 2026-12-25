//! Tests of where the Settings window and its parts lie, on which page a row stands, and what a click there opens.

use std::path::Path;

use kx_module_api::page::SubPage;
use kx_theme::Themes;

use super::*;
use crate::shots::table::{Shots, Spot, tests::shipped};

mod choices;
mod drawn;

/// kx-ui's names of the parts.
const NAMES: &str = include_str!("../../../../../crates/kx-ui/qml/SetNames.qml");

const WORK: Rect = Rect {
    x: 0,
    y: 0,
    w: 1920,
    h: 1020,
};

/// The row that opens the features.
const OPENS: &str = "kernel.features";

/// The window at two pixels to a unit.
fn window() -> Window {
    let shape = Themes::shipped().expect("themes").shape.settings;
    Window::new(&shape, 640, WORK, 4.0, 2.0)
}

#[test]
fn the_groups_and_parts_are_named_as_the_product_names_them() {
    for id in [RAIL, HEAD, FOOT, ROW, THEME, ADVANCED, FEATURES] {
        assert!(NAMES.contains(&format!("\"{id}\"")), "{id}");
    }
    for part in HEADS.iter().chain(&TURNS) {
        assert!(NAMES.contains(&format!("{part}: \"{part}\"")), "{part}");
    }
    let list = list().expect("a section");
    for id in [&list].into_iter().chain(&pager()) {
        assert_eq!(known(id), Ok(()));
    }
}

#[test]
fn a_part_that_settings_does_not_have_is_refused() {
    let has = [
        "settings.rail.mouse",
        "settings.rail.system",
        "settings.head.close",
        "settings.head.advanced",
        "settings.foot.next",
        "settings.row.mouse.hold_ms",
        "settings.row.ui.sound_rclick",
        "settings.row.kernel.features",
        "settings.row.features.mouse",
        "settings.row.ui.word_menu",
        "settings.theme.dolch",
    ];
    for id in has {
        assert_eq!(known(id), Ok(()));
    }
    let none = [
        "settings.rail.mice",
        "settings.head.open",
        "settings.foot.first",
        "settings.row.mouse.hold",
        "settings.row.none.hold_ms",
        "settings.row.features.none",
        "settings.theme.none",
        "settings.rail",
        "rclick",
    ];
    for id in none {
        assert!(known(id).expect_err(id).contains(id));
    }
}

#[test]
fn it_stands_in_the_upper_right_corner_at_its_smallest_width() {
    assert_eq!(window().at, area::rect(1920 - 1280 - 8, 8, 1280, 1120));
}

/// Settings as it stands on the first page of the section of `row`.
fn on(row: &str) -> Stand {
    Stand::at(pages::row(row).expect("a row").section)
}

/// The part `id` in units from the window's corner, on the page that has the hold time.
fn units(id: &str) -> [i32; 4] {
    let on = match id {
        "settings.head.advanced" => on("ui.sound_rclick"),
        _ => on("mouse.hold_ms"),
    };
    let (w, r) = (window(), window().part(id, &on).expect("a part"));
    let r = area::within(r, w.at);
    [r.x, r.y, r.w, r.h].map(|v| v / 2)
}

#[test]
fn its_parts_lie_where_its_layout_puts_them() {
    assert_eq!(units("settings.rail.look"), [10, 46, 212, 36]);
    assert_eq!(units("settings.rail.system"), [10, 46 + 12 * 39, 212, 36]);
    assert_eq!(units("settings.row.mouse.hold_ms"), [232, 90, 398, 74]);
    assert_eq!(units("settings.foot.previous"), [341, 510, 52, 40]);
    assert_eq!(units("settings.foot.next"), [469, 510, 52, 40]);
    assert_eq!(units("settings.head.close"), [598, 7, 36, 32]);
    let [x, y, w, h] = units("settings.head.advanced");
    assert_eq!((x + w, y, h), (630, 48, 34));
}

#[test]
fn a_numbers_row_has_a_button_at_each_side_of_its_value() {
    let (w, id) = (window(), "settings.row.mouse.hold_ms");
    let on = on("mouse.hold_ms");
    let [less, more] = [0, 1].map(|n| w.button(id, n, &on).expect("a button"));
    let all = w.buttons(id, &on).expect("both");
    assert_eq!(area::union(less, more), all);
    assert_eq!((less.w, less.h, all.w), (84, 84, 424));
    let well = w.between(id, &on).expect("its value");
    assert_eq!((well.x, well.w), (less.x + less.w, 424 - 2 * 84));
    let row = w.part(id, &on).expect("the row");
    assert_eq!(row.x + row.w - 24, all.x + all.w);
}

#[test]
fn a_switch_is_one_button_with_its_word_at_the_rows_end() {
    let (w, id) = (window(), "settings.row.ui.sound_rclick");
    let on = on("ui.sound_rclick");
    let (row, all) = (w.part(id, &on), w.buttons(id, &on));
    let (row, all) = (row.expect("the row"), all.expect("a switch"));
    assert_eq!((all.w, all.x + all.w), (2 * 124, row.x + row.w - 24));
    assert_eq!([0, 1].map(|n| w.button(id, n, &on)), [Some(all), None]);
    assert_eq!(w.between(id, &on), None, "it has no value");
}

/// The top of the row `id` in units from the first row's while Settings stands at `on`; none when it is on another page.
fn down(id: &str, on: &Stand) -> Option<i32> {
    let (w, first) = (window(), units("settings.row.mouse.hold_ms")[1]);
    let row = w.part(&format!("{ROW}.{id}"), on)?;
    Some((row.y - w.at.y) / 2 - first)
}

#[test]
fn a_row_shows_on_its_own_page_alone_and_in_its_place_there() {
    let mut sounds = on("ui.sound_rclick");
    assert_eq!(down("ui.sound_rclick", &sounds), Some(2 * 80));
    let others = ["ui.hold_ring", "ui.tips", "mouse.hold_ms", "ui.mode"];
    assert!(others.iter().all(|id| down(id, &sounds).is_none()));
    sounds.turn(true, 3);
    assert_eq!(down("ui.hold_ring", &sounds), Some(0), "the sixth of six");
    assert_eq!(down("ui.sound_rclick", &sounds), None);
    let two = sounds;
    sounds.turn(true, 3);
    assert_eq!(sounds, two, "there is no third page");
    let look = on("ui.theme");
    assert_eq!(down("ui.mode", &look), Some(3 * 80), "under the cards");
    let langs = on("keyboard.lang_key");
    assert_eq!(down("keyboard.lang_key", &langs), Some(0));
}

/// A click on the middle of the part `id` while Settings stands at `on`.
fn click(on: &mut Stand, id: &str) -> Result<(), String> {
    let (w, all) = (window(), window().part(id, on).expect("a part"));
    w.click(on, area::point(all, [0.5, 0.5]))
}

#[test]
fn a_click_opens_a_section_its_pages_and_what_a_row_opens() {
    let mut at = Stand::at(Section::ALL[0]);
    let mut go = |id: &str| {
        click(&mut at, id).expect("done");
        (at.section, at.advanced, at.sub, at.page)
    };
    let (sounds, system) = (Section::Sounds, Section::System);
    assert_eq!(go("settings.rail.sounds"), (sounds, false, None, 0));
    assert_eq!(go("settings.foot.next"), (sounds, false, None, 1));
    assert_eq!(go("settings.foot.previous"), (sounds, false, None, 0));
    assert_eq!(go("settings.head.advanced"), (sounds, true, None, 0));
    assert_eq!(go("settings.row.ui.tips"), (sounds, true, None, 0));
    assert_eq!(go("settings.rail.system"), (system, false, None, 0));
    let features = Some(SubPage::Features);
    assert_eq!(
        go("settings.row.kernel.features"),
        (system, false, features, 0)
    );
    let (w, mouse) = (window(), "settings.row.features.mouse");
    assert_eq!(down("features.mouse", &at), Some(0), "it stands first");
    assert!(w.part("settings.row.features.snip", &at).is_none());
    assert_eq!(w.part("settings.head.advanced", &at), None, "Back is there");
    let switch = w.button(mouse, 0, &at).expect("its switch");
    assert_eq!(switch, w.buttons(mouse, &at).expect("all"));
}

#[test]
fn a_click_that_would_act_outside_the_test_build_is_refused() {
    let out = [
        "kernel.sign_in",
        "kernel.settings_folder",
        "kernel.quit",
        "kernel.maker",
        "kernel.website",
        "kernel.problems",
        "kernel.parts",
        "news.look_now",
    ];
    for id in out {
        let why = stays(&format!("{ROW}.{id}")).expect_err(id);
        assert!(why.contains(id) && why.contains("outside"), "{why}");
    }
    let within = ["kernel.features", "mouse.hold_ms", "keyboard.reset_size"];
    for id in within {
        assert_eq!(stays(&format!("{ROW}.{id}")), Ok(()));
    }
    assert_eq!(stays("settings.rail.system"), Ok(()));
    let mut system = on("kernel.quit");
    assert!(click(&mut system, "settings.row.kernel.sign_in").is_err());
}

#[test]
fn every_page_file_of_the_product_is_read_and_the_features_stand_as_the_app_adds_them() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let all = std::fs::read_dir(crates).expect("the crates");
    let files = all.filter_map(|c| {
        c.ok()?
            .path()
            .join("settings-page.toml")
            .canonicalize()
            .ok()
    });
    let mut rows = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a page file");
        rows += kx_module_api::page::Page::parse(&text)
            .expect("it reads")
            .rows
            .len();
    }
    assert_eq!(pages::count(), rows);
    let boot = include_str!("../../../../../apps/keyxtend/src/boot.rs");
    let places =
        LISTED.map(|id| boot.find(&format!("#[cfg(feature = \"mod-{id}\")]\n    list.push")));
    assert!(
        places.iter().all(Option::is_some) && places.is_sorted(),
        "{places:?}"
    );
}

#[test]
fn a_wider_window_gives_its_rows_the_room_and_leaves_its_list_as_it_was() {
    let shape = Themes::shipped().expect("themes").shape.settings;
    let (least, wide) = (window(), Window::new(&shape, 700, WORK, 4.0, 2.0));
    assert_eq!(wide.at, area::rect(1920 - 1400 - 8, 8, 1400, 1120));
    let part =
        |w: &Window, id| area::within(w.part(id, &on("mouse.hold_ms")).expect("a part"), w.at);
    for id in ["settings.row.mouse.hold_ms", "settings.rail.mouse"] {
        let (was, is) = (part(&least, id), part(&wide, id));
        let more = if id.starts_with(ROW) { 120 } else { 0 };
        assert_eq!((is.x, is.y, is.w - was.w), (was.x, was.y, more), "{id}");
    }
}

#[test]
fn the_words_of_its_list_lie_between_their_icon_and_their_lines_end() {
    let (table, themes) = (shipped(), Themes::shipped().expect("themes"));
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join(&table.window.fonts);
    let (w, shape) = (window(), &themes.shape.settings);
    for look in &table.look {
        let look = &themes.find(&look.theme).expect("a theme").look;
        for lang in &table.lang {
            let words = Words::new(shape, look, lang, &fonts).expect("words");
            let at = |section| w.words(&words, &Stand::at(section));
            let (lit, plain) = (at(Section::System), at(Section::Sounds));
            assert_eq!(
                (lit.len(), plain.len()),
                (15, 15),
                "with title and Advanced"
            );
            assert!(lit[12].w > plain[12].w && lit[1].w < plain[1].w);
            for (section, r) in sections().zip(&lit) {
                let line = w.part(&format!("{RAIL}.{section}"), &on("ui.theme"));
                let line = line.expect("a line");
                let [start, end] = [r.x - line.x, line.x + line.w - r.x - r.w];
                let (icon, far) = if lang.rtl() {
                    (end, start)
                } else {
                    (start, end)
                };
                let begins = if lang.rtl() { 24 } else { 76 };
                assert_eq!(icon, begins, "{} {section}", lang.name);
                assert!(far >= 24, "{} {section}: {far}", lang.name);
            }
            let title = area::within(plain[13], w.at);
            let from = if lang.rtl() {
                title.x + title.w
            } else {
                title.x
            };
            let want = if lang.rtl() { 2 * 550 } else { 2 * 86 };
            assert_eq!(from, want, "{}: {title:?}", lang.name);
        }
    }
}
