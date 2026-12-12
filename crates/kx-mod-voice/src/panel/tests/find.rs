//! The Models page's find state (P13.5 design §5): a chip click by its place, the search line capped at `find_max`, a
//! change back to page one with the tick cleared, All once the chosen service goes, a late chip click dropped, and the
//! state lasting until the panel closes, its text never printed.

use kx_module_api::ports::{BarPlace, FindRow, ModelChip, VoiceBar, VoicePage, VoiceSheet};

use super::*;
use crate::models::table;
use crate::settings::FIND_MAX;
use crate::view::find::found;
use crate::view::find::tests::{list, rig_on};

/// The Models page's find row as it shows now over the whole list.
fn row(rig: &mut Rig) -> FindRow {
    let all = list(rig);
    rig.with(|p, f| found(&p.find, all, f).row)
}

/// Turns to the list's second page and ticks its first row.
pub(super) fn tick_on_page_two(rig: &mut Rig) {
    rig.click(&VoiceClick::Page { back: false });
    rig.click(&VoiceClick::Row(0));
    assert_eq!((rig.panel.at, rig.panel.ticks.len()), (1, 1));
}

/// True when the list is back on its first page with nothing ticked or held.
pub(super) fn on_page_one(rig: &Rig) -> bool {
    rig.panel.at == 0 && rig.panel.ticks.is_empty() && rig.panel.hold.is_none()
}

#[test]
fn a_chip_or_a_text_change_goes_back_to_page_one_and_clears_the_tick() {
    let mut rig = rig_on(&["groq"]);
    tick_on_page_two(&mut rig);
    rig.click(&VoiceClick::Chip(0));
    assert!(on_page_one(&rig), "All chosen");
    assert_eq!(row(&mut rig).chip, 0);
    // A search for "a" keeps a second page to tick on.
    let changes: [fn(&mut Panel, &Facts<'_>); 3] = [
        |p, f| p.find_write("a ", f),
        |p, _| p.find_erase(),
        |p, _| p.find_clear(),
    ];
    for change in changes {
        tick_on_page_two(&mut rig);
        rig.with(change);
        assert!(on_page_one(&rig));
    }
}

/// Reopens the panel on Models with English's last model picked, so the first opening holds its page past page one.
fn held_past_page_one(rig: &mut Rig) {
    let last = table().unwrap().order("en").rows.last().unwrap().id.clone();
    rig.settings.picks.insert("en".into(), last);
    rig.click(&VoiceClick::Button(PanelButton::Close));
    rig.panel.open();
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig.view();
    assert!(rig.panel.at > 0 && rig.panel.hold.is_some(), "held");
}

#[test]
fn a_chip_or_a_text_change_lets_go_of_the_choice_held_past_page_one() {
    let mut rig = rig_on(&["groq"]);
    held_past_page_one(&mut rig);
    rig.click(&VoiceClick::Chip(0));
    assert!(on_page_one(&rig), "a chip change");
    held_past_page_one(&mut rig);
    rig.with(|p, f| p.find_write("a ", f));
    assert!(on_page_one(&rig), "a text change");
}

#[test]
fn the_chip_already_chosen_and_an_empty_line_change_nothing() {
    let mut rig = rig_on(&["groq"]);
    tick_on_page_two(&mut rig);
    rig.click(&VoiceClick::Chip(1));
    rig.with(|p, _| p.find_erase());
    rig.with(|p, _| p.find_clear());
    rig.click(&VoiceClick::Chip(9));
    assert_eq!(
        (rig.panel.at, rig.panel.ticks.len()),
        (1, 1),
        "This PC was chosen"
    );
}

#[test]
fn a_chip_click_off_the_models_page_does_nothing() {
    let mut rig = rig_on(&["groq"]);
    rig.click(&VoiceClick::Button(PanelButton::Back));
    rig.click(&VoiceClick::Chip(2));
    rig.with(|p, f| p.find_write("wh", f));
    let find = row(&mut rig);
    assert_eq!((find.chip, find.text.expose().as_str()), (1, ""));
}

#[test]
fn a_chosen_service_turned_off_or_cloud_turned_off_shows_all_chosen() {
    let mut rig = rig_on(&["groq", "openrouter"]);
    rig.click(&VoiceClick::Chip(2));
    assert_eq!(row(&mut rig).chip, 2);
    rig.settings.cloud = false;
    rig.view();
    let find = row(&mut rig);
    assert_eq!((find.chip, &find.chips[0]), (0, &ModelChip::All));
    rig.settings.cloud = true;
    assert_eq!(row(&mut rig).chip, 0, "the choice went back to All");
    rig.click(&VoiceClick::Chip(3));
    assert_eq!(row(&mut rig).chip, 3, "OpenRouter");
    rig.settings.services.remove("openrouter");
    assert_eq!(row(&mut rig).chip, 0, "turned Off");
}

#[test]
fn a_chip_click_on_chips_that_changed_since_is_dropped() {
    let mut rig = rig_on(&["groq"]);
    rig.click(&VoiceClick::Chip(ALL));
    rig.view();
    let seen = rig.round;
    let groq = rig.settings.services.remove("groq").unwrap();
    rig.settings.services.insert("openrouter".into(), groq);
    rig.view();
    rig.click_at(seen, &VoiceClick::Chip(2));
    assert_eq!(row(&mut rig).chip, 0, "the click meant Groq");
    rig.click(&VoiceClick::Chip(2));
    assert_eq!(
        row(&mut rig).chip,
        2,
        "OpenRouter, clicked on the chips shown"
    );
}

#[test]
fn a_chip_click_names_the_chip_the_last_view_drew() {
    let mut rig = rig_on(&["groq"]);
    rig.view();
    let groq = rig.settings.services.remove("groq").unwrap();
    rig.settings.services.insert("openrouter".into(), groq);
    let round = rig.round;
    rig.click_at(round, &VoiceClick::Chip(2));
    assert_eq!(
        row(&mut rig).chip,
        0,
        "it meant Groq, now gone, so All shows"
    );
}

#[test]
fn chips_drawn_anew_drop_a_late_chip_click_even_when_the_rows_stay() {
    let mut rig = rig_on(&["groq"]);
    let mut view = rig.view().unwrap();
    let seen = rig.round;
    let VoiceSheet::Models(sheet) = &mut view.sheet else {
        panic!("not Models");
    };
    sheet.find.chips = vec![ModelChip::All, ModelChip::Local];
    let page = VoicePage {
        round: seen + 1,
        bar: VoiceBar::Hidden,
        panel: Some(view),
        place: BarPlace::Above,
        sounds: true,
        mark: None,
    };
    rig.panel.told(&page);
    rig.click_at(seen, &VoiceClick::Chip(0));
    assert_eq!(row(&mut rig).chip, 1, "This PC stays");
}

#[test]
fn find_max_caps_the_search_line() {
    let mut rig = rig_on(&[]);
    rig.settings.find_max = *FIND_MAX.start();
    let max = usize::from(rig.settings.find_max);
    rig.with(|p, f| p.find_write(&" ".repeat(max * 2), f));
    // A line takes letters until it holds more than its most, as every typed line does.
    assert_eq!(row(&mut rig).text.expose().len(), max + 1);
    // Blanks alone are no search, so the whole list stays to tick on.
    tick_on_page_two(&mut rig);
    rig.with(|p, f| p.find_write("b", f));
    assert_eq!(
        (rig.panel.at, rig.panel.ticks.len()),
        (1, 1),
        "a full line takes nothing"
    );
}

#[test]
fn the_find_state_lasts_while_the_panel_is_open_and_never_prints_its_text() {
    let mut rig = rig_on(&["groq"]);
    rig.click(&VoiceClick::Chip(2));
    rig.with(|p, f| p.find_write(TYPED, f));
    assert!(!format!("{:?}", rig.panel).contains(TYPED), "the panel");
    assert!(
        !format!("{:?}", row(&mut rig)).contains(TYPED),
        "the find row"
    );
    rig.click(&VoiceClick::Button(PanelButton::Back));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let kept = row(&mut rig);
    assert_eq!((kept.chip, kept.text.expose().as_str()), (2, TYPED));
    rig.click(&VoiceClick::Button(PanelButton::Close));
    rig.panel.open();
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let fresh = row(&mut rig);
    let local = (1, "");
    assert_eq!(
        (fresh.chip, fresh.text.expose().as_str()),
        local,
        "the language's choice is on this PC"
    );
}
