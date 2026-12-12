//! The find line's aim (P13.5 design §5, ADR-0072): a click aims it and holds the list's language, the next lets it
//! go; leaving the page, closing the panel or a way to a row lets it go too, but a folder made for a download
//! asked on the page keeps it; the keyboard hears its search.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudBand, CloudLine, LayoutChanged, LayoutId, ModelRow, PanelLine, VoiceLang,
};

use super::folder::make_mine;
use super::*;
use crate::models::{Row, table};
use crate::settings::PICKS;
use crate::view::find::tests::rig_on;

mod props;

/// A click on the find line, its place ignored.
pub(super) fn aim(rig: &mut Rig) {
    let at = Redacted::new(0);
    rig.click(&VoiceClick::Caret {
        line: CloudLine::Find,
        at,
    });
}

/// An Arabic layout.
pub(super) fn arabic() -> LayoutChanged {
    LayoutChanged {
        id: LayoutId::new(2),
        iso: "ar".into(),
        name: "العربية".into(),
        rtl: true,
    }
}

/// The list as drawn: the language it names, its keys in order, its rows with their marks, the band and the aim.
#[derive(Debug, PartialEq)]
struct Drawn {
    lang: VoiceLang,
    keys: Vec<Key>,
    rows: Vec<ModelRow>,
    band: Option<CloudBand>,
    aimed: bool,
}

/// The Models page as drawn now.
fn drawn(rig: &mut Rig) -> Drawn {
    let view = rig.view().unwrap();
    let sheet = models(&view);
    Drawn {
        lang: view.lang.clone(),
        keys: rig.panel.shown.clone(),
        rows: sheet.rows.clone(),
        band: sheet.band,
        aimed: sheet.find.aimed,
    }
}

/// The whole list under All drawn for English, then for Arabic; then the line aimed on Arabic, English back in front.
fn held_on_arabic(rig: &mut Rig) -> (Drawn, Drawn) {
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    rig.click(&VoiceClick::Chip(ALL));
    let english = rig.front.clone();
    let en = drawn(rig);
    rig.front = arabic();
    let ar = drawn(rig);
    aim(rig);
    rig.front = english;
    (en, ar)
}

#[test]
fn aimed_on_arabic_the_list_and_its_language_stay_arabics_after_a_switch_to_english() {
    let mut rig = rig_on(&["groq"]);
    let (en, ar) = held_on_arabic(&mut rig);
    assert_ne!(en.keys, ar.keys, "two lists");
    assert_eq!(drawn(&mut rig), Drawn { aimed: true, ..ar });
}

#[test]
fn letting_go_after_the_switch_follows_english() {
    let mut rig = rig_on(&["groq"]);
    let (en, _) = held_on_arabic(&mut rig);
    aim(&mut rig);
    assert_eq!(drawn(&mut rig), en);
}

#[test]
fn a_let_go_on_another_language_goes_to_page_one_with_no_tick_and_on_the_same_keeps_them() {
    let mut rig = rig_on(&["groq"]);
    rig.click(&VoiceClick::Chip(ALL));
    let english = rig.front.clone();
    for (aimed_on, kept) in [(arabic(), false), (english.clone(), true)] {
        rig.front = aimed_on;
        aim(&mut rig);
        rig.front = english.clone();
        rig.click(&VoiceClick::Page { back: false });
        rig.click(&VoiceClick::Row(0));
        let ticked = (rig.panel.at, rig.panel.ticks.len());
        assert_eq!(ticked, (1, 1), "ticked on page two");
        aim(&mut rig);
        let left = (rig.panel.at, rig.panel.ticks.len());
        assert_eq!(left, if kept { ticked } else { (0, 0) });
    }
}

#[test]
fn leaving_the_page_lets_go_and_the_list_follows_the_layout_in_front() {
    let mut rig = rig_on(&["groq"]);
    let (en, _) = held_on_arabic(&mut rig);
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert!(!rig.panel.find.aimed(), "let go");
    assert_eq!(rig.with(|p, f| p.line(f)), Some(PanelLine::None));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    assert_eq!(drawn(&mut rig), en, "All kept, on English");
}

#[test]
fn closing_the_panel_lets_go_and_holds_nothing() {
    let mut rig = rig_on(&["groq"]);
    held_on_arabic(&mut rig);
    rig.click(&VoiceClick::Button(PanelButton::Close));
    assert!(!rig.panel.find.aimed() && rig.panel.held_front().is_none());
    assert_eq!(rig.with(|p, f| p.line(f)), None);
    rig.panel.open();
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let view = rig.view().unwrap();
    let lang = (view.lang.iso.as_str(), models(&view).find.aimed);
    assert_eq!(lang, ("en", false));
}

#[test]
fn a_chip_a_row_or_a_button_keeps_the_aim_and_use_picks_for_the_held_language() {
    let mut rig = rig_on(&["groq"]);
    let second = table().unwrap().order("ar").rows[1];
    rig.holds(&[second]);
    held_on_arabic(&mut rig);
    rig.click(&VoiceClick::Chip(THIS_PC));
    let at = place(&mut rig, &second.name);
    rig.click(&VoiceClick::Row(at));
    let view = rig.view().unwrap();
    let held = (view.lang.iso.as_str(), models(&view).find.aimed);
    assert_eq!(held, ("ar", true), "after a chip and a row");
    assert!(view.acts.contains(&PanelButton::Use));
    let mut picks = rig.settings.picks.clone();
    picks.insert("ar".into(), second.id.clone());
    let want = [Do::Set(PICKS, toml::Value::try_from(&picks).unwrap())];
    assert_eq!(rig.click(&VoiceClick::Button(PanelButton::Use)), want);
    assert!(rig.panel.find.aimed(), "after a button");
}

#[test]
fn the_line_tells_its_text_before_the_caret_while_aimed_and_never_prints_it() {
    let mut rig = rig_on(&[]);
    let line = |rig: &mut Rig| rig.with(|p, f| p.line(f));
    rig.with(|p, f| p.find_write(TYPED, f));
    assert_eq!(line(&mut rig), Some(PanelLine::None), "not aimed");
    aim(&mut rig);
    let told = line(&mut rig);
    let search = Some(PanelLine::Search(Redacted::new(TYPED.into())));
    assert_eq!(told, search);
    let prints = [
        format!("{told:?}"),
        format!("{:?}", rig.panel.find),
        format!("{:?}", rig.panel),
    ];
    for shown in prints {
        assert!(!shown.contains(TYPED), "{shown}");
    }
    aim(&mut rig);
    assert_eq!(line(&mut rig), Some(PanelLine::None), "let go");
}

/// English's last model, which sits past page one, picked in `rig`.
fn last_picked(rig: &mut Rig) -> &'static Row {
    let last = table().unwrap().order("en").rows.last().copied().unwrap();
    rig.settings.picks.insert("en".into(), last.id.clone());
    last
}

/// True when the Models page shows `row` past page one, on English, with the line not aimed.
fn shows(rig: &mut Rig, row: &Row) -> bool {
    let view = rig.view().unwrap();
    let sheet = models(&view);
    let named = sheet.rows.iter().any(|r| *r.name.expose() == row.name);
    named && rig.panel.at > 0 && view.lang.iso == "en" && !sheet.find.aimed
}

#[test]
fn the_bars_download_lets_go_of_the_held_language_and_shows_its_row_past_page_one() {
    let mut rig = Rig::foldered();
    rig.scan(Vec::new());
    let last = last_picked(&mut rig);
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig.click(&VoiceClick::Page { back: true });
    assert_eq!(rig.panel.hold, None, "the opening's hold let go");
    let english = rig.front.clone();
    rig.front = arabic();
    aim(&mut rig);
    rig.front = english;
    let out = rig.with(|p, f| p.download_for("en", f));
    assert!(matches!(&out[..], [Do::Fetch { row, .. }] if *row == last.id));
    assert!(shows(&mut rig, last));
}

#[test]
fn back_from_the_folders_and_a_made_folder_show_a_first_download_past_page_one() {
    let mut rig = Rig::new();
    let last = last_picked(&mut rig);
    rig.with(|p, f| p.download_for("en", f));
    assert!(shows(&mut rig, last), "the bar's Download");
    rig.click(&VoiceClick::Button(PanelButton::Change));
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert!(shows(&mut rig, last), "Back from the drives");
    make_mine(&mut rig);
    assert!(shows(&mut rig, last), "a made folder");
}

#[test]
fn a_folder_made_for_a_download_asked_on_the_page_empties_the_search_and_keeps_the_held_list() {
    let mut rig = Rig::new();
    let last = table().unwrap().order("ar").rows.last().copied().unwrap();
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let english = rig.front.clone();
    rig.front = arabic();
    aim(&mut rig);
    rig.front = english;
    rig.with(|p, f| p.find_write(&last.name, f));
    let at = place(&mut rig, &last.name);
    rig.click(&VoiceClick::Row(at));
    rig.click(&VoiceClick::Button(PanelButton::Download));
    let out = rig.click(&VoiceClick::Confirm(true));
    let [Do::Make(dir)] = &out[..] else {
        panic!("no folder made: {out:?}");
    };
    rig.panel.made(&dir.clone(), Ok(()));
    let view = rig.view().unwrap();
    let find = &models(&view).find;
    let kept = (
        view.lang.iso.as_str(),
        find.aimed,
        find.text.expose().as_str(),
    );
    assert_eq!(kept, ("ar", true, ""), "the search emptied, the aim kept");
    let named = models(&view)
        .rows
        .iter()
        .any(|r| *r.name.expose() == last.name);
    assert!(
        named && rig.panel.at > 0,
        "Arabic's last row, past page one"
    );
}
