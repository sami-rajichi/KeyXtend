//! Pages hold the rows that fit (P15): the page gives its room and a note's band, and the hub pages rows by the slots
//! of `[settings.page] slot_least_px` that fit, a note taking the slots that hold its band, never more than
//! `[ui] page_rows`. Translate into holds the languages of that height that fit under its band.

use super::{SetRig, id, sane};
use kx_module_api::page::Page;
use kx_module_api::ports::{OwnerSection, SectionState};
use kx_theme::Themes;
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::sync::Arc;
use toml::{Table, Value};

/// The rows the made-up owner shows.
const ROWS: usize = 12;

/// The window over one made-up owner with `ROWS` switches on the Look page, at the `[ui] page_rows` default.
pub fn twelve() -> SetRig {
    let row = |i| {
        format!("[[rows]]\nkey = \"r{i}\"\nkind = \"switch\"\nsection = \"look\"\norder = {i}\n")
    };
    let text = (0..ROWS).map(row).collect::<Vec<_>>().join("\n");
    let values: Table = (0..ROWS)
        .map(|i| (format!("r{i}"), Value::Boolean(true)))
        .collect();
    let owners = vec![OwnerSection {
        owner: id("twelve"),
        page: Some(Arc::new(Page::parse(&text).unwrap())),
        values: values.clone(),
        defaults: values,
        state: SectionState::Editable,
        offers: Arc::default(),
    }];
    let rule = sane(&owners);
    SetRig::over(owners, rule)
}

/// A slot's least height and the gap between slots, from the tokens the window draws with.
fn least() -> (f64, f64) {
    let page = Themes::shipped().unwrap().shape.settings.page;
    (f64::from(page.slot_least_px), f64::from(page.slot_px[1]))
}

/// The room `n` slots of their least height take, with their gaps.
fn room(n: u32) -> f64 {
    let (slot, gap) = least();
    f64::from(n) * (slot + gap) - gap
}

/// Each page of section `name` by its row keys, turning from the first to the last.
pub fn pages(rig: &SetRig, name: &str) -> Vec<Vec<String>> {
    rig.go(name);
    let keys = |v: Json| -> Vec<String> {
        let rows = v["rows"].as_array().unwrap().iter();
        rows.map(|r| r["key"].as_str().unwrap().to_owned())
            .collect()
    };
    let mut out = vec![keys(rig.view())];
    while rig.act(acts::PAGE, "", "", 1) {
        out.push(keys(rig.view()));
    }
    out
}

/// How many rows each page of the Look page shows.
fn per_page(rig: &SetRig) -> Vec<usize> {
    pages(rig, "look").iter().map(Vec::len).collect()
}

#[test]
fn twelve_rows_page_three_to_a_page_in_the_room_of_three() {
    let rig = twelve();
    assert_eq!(per_page(&rig), [5, 5, 2], "the [ui] page_rows default");
    rig.woken();
    assert_eq!(
        rig.rig.hub.settings_fit(room(3), 0.0),
        3,
        "the slots a page holds"
    );
    assert_eq!(
        rig.woken(),
        0,
        "a new count: the window reads the view itself"
    );
    assert_eq!(per_page(&rig), [3, 3, 3, 3]);
}

#[test]
fn no_room_counts_as_one_slot() {
    let rig = twelve();
    assert_eq!(rig.rig.hub.settings_fit(0.0, 0.0), 1);
    assert_eq!(per_page(&rig), [1; ROWS]);
    assert_eq!(
        rig.rig.hub.settings_fit(f64::NAN, f64::NAN),
        1,
        "a room that does not read"
    );
}

#[test]
fn a_room_above_page_rows_changes_nothing() {
    let rig = twelve();
    let before = rig.view();
    rig.woken();
    assert_eq!(
        rig.rig.hub.settings_fit(room(9), 0.0),
        5,
        "[ui] page_rows still"
    );
    assert_eq!(rig.woken(), 0, "the window reads the view itself");
    assert_eq!(rig.view(), before);
}

#[test]
fn a_rows_note_takes_its_bands_slots_so_slots_keep_their_least() {
    let rig = SetRig::new();
    let (slot, _) = least();
    rig.rig.hub.settings_fit(room(4), 0.0);
    assert_eq!(pages(&rig, "look"), [["theme", "mode"]], "no band, no cost");
    // The mode row's note (Light or dark) takes one slot of its band, so the theme cards and it pass four slots.
    rig.woken();
    assert_eq!(
        rig.rig.hub.settings_fit(room(4), slot / 2.0),
        4,
        "the same count"
    );
    assert_eq!(rig.woken(), 1, "a new note alone wakes the view");
    assert_eq!(pages(&rig, "look"), [vec!["theme"], vec!["mode"]]);
}

/// A narrow window gives a note two lines, which the slots of the usual height hold in one.
#[test]
fn a_note_that_one_slot_of_this_room_holds_starts_no_page() {
    let rig = SetRig::new();
    let page = Themes::shipped().unwrap().shape.settings.page;
    let (slot, gap) = least();
    let band = f64::midpoint(slot + gap, f64::from(page.slot_px[0]) + gap);
    let usual = room(5) + 5.0 * (f64::from(page.slot_px[0]) - slot);
    rig.rig.hub.settings_fit(usual, band);
    assert_eq!(pages(&rig, "look"), [["theme", "mode"]]);
    rig.rig.hub.settings_fit(room(5), band);
    assert_eq!(
        pages(&rig, "look"),
        [vec!["theme"], vec!["mode"]],
        "two slots where they are at their least"
    );
}

#[test]
fn translate_into_holds_the_languages_that_fit_under_its_band() {
    let rig = SetRig::new();
    rig.go("selection");
    assert!(rig.act(acts::OPEN, "selection", "translate_to", 0));
    let shown = || rig.view()["translate"]["rows"].as_array().unwrap().len();
    assert_eq!(shown(), 5, "[ui] page_rows");
    let ((slot, _), shape) = (least(), Themes::shipped().unwrap().shape.settings);
    let row = slot + f64::from(shape.lists.row_px[1]);
    let under = |n: f64| f64::from(shape.langs.band_px[0]) + n * row;
    rig.rig.hub.settings_fit(under(3.0), 0.0);
    assert_eq!(shown(), 3, "languages of their least height under the band");
    rig.rig.hub.settings_fit(under(4.0), 0.0);
    rig.woken();
    assert_eq!(
        rig.rig.hub.settings_fit(under(5.0), 0.0),
        5,
        "the page's slots stay"
    );
    assert_eq!(
        rig.woken(),
        1,
        "a new count of languages alone wakes the view"
    );
    assert_eq!(shown(), 5);
}
