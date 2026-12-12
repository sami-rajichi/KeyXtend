//! The ways into and out of Compare's Summary: it opens from the results too and Back returns to them, it lets go of
//! Compare's search line, hides its find row and its note, keeps a run's language, and Back returns to the page it
//! left.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    BarButton, BarHint, CloudLine, CompareSheet, PanelButton, PanelKey, PanelLine, SpeechNote,
    VoiceClick,
};

use super::{SIX, arabic, on_compare, sheet, summary};
use crate::compare::Act;
use crate::compare::tests::{SET, done};
use crate::panel::Do;
use crate::panel::rig::Rig;

/// Starts the first set text, giving the run's take.
fn start(rig: &mut Rig) -> u32 {
    let set = Redacted::new(SET.to_owned());
    let out = rig.click(&VoiceClick::Compare { set, at: 0 });
    let [Do::Compare(Act::Open { take, .. })] = out[..] else {
        panic!("no start: {out:?}");
    };
    take
}

/// Runs the first set text through every ticked model, so the results show.
fn ran(rig: &mut Rig) {
    let take = start(rig);
    rig.panel.compare_note(take, SpeechNote::Heard);
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    let models = rig.panel.compare().plan().unwrap().entrants.len();
    for _ in 0..=models {
        rig.panel.compare_note(take, done(900, 800));
    }
}

/// Compare's find row as drawn: its search text, whether it takes the keyboard, and its chosen chip.
fn search(rig: &mut Rig) -> (String, bool, u8) {
    let CompareSheet::Ready { find: Some(f), .. } = sheet(rig) else {
        panic!("no search line on Compare");
    };
    (f.text.expose().clone(), f.aimed, f.chip)
}

/// A click on Compare's search line.
fn aim(rig: &mut Rig) {
    let at = Redacted::new(0);
    rig.click(&VoiceClick::Caret {
        line: CloudLine::Find,
        at,
    });
}

/// The language the shown list is in, by its code.
fn lang(rig: &mut Rig) -> String {
    rig.view().unwrap().lang.iso
}

#[test]
fn the_summary_sits_beside_compare_again_on_the_results_and_back_returns_to_them() {
    let mut rig = on_compare(Vec::new());
    ran(&mut rig);
    let results = sheet(&mut rig);
    assert!(matches!(results, CompareSheet::Results { .. }));
    let acts = rig.view().unwrap().acts;
    assert!(acts.contains(&PanelButton::Rerun) && acts.contains(&PanelButton::Summary));
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    let rows = summary(&mut rig).unwrap();
    let read = rows.iter().map(|r| (r.read, r.wait_ms)).collect::<Vec<_>>();
    assert_eq!(read, vec![(1, 900); rows.len()], "the run just kept");
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(sheet(&mut rig), results, "the results as they were");
}

#[test]
fn opening_the_summary_lets_go_of_compares_search_line_and_hides_its_row() {
    let mut rig = on_compare(Vec::new());
    aim(&mut rig);
    assert!(search(&mut rig).1, "aimed");
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert!(!rig.panel.picks.find.aimed(), "let go as the Summary opens");
    assert_eq!(rig.with(|p, f| p.line(f)), Some(PanelLine::None));
    let front = rig.front.clone();
    rig.panel.picks.find.aim(&front);
    let key = PanelKey::Text(Redacted::new("w".to_owned()));
    rig.with(|p, f| p.line_key(&key, f));
    assert_eq!(
        rig.panel.picks.find.text(),
        "",
        "a hidden line takes no letter, even aimed"
    );
    rig.panel.picks.find.release();
    rig.click(&VoiceClick::Chip(1));
    aim(&mut rig);
    // Both Summary guards must break for this to fail; each bites alone above and in the run's-language test below.
    assert!(
        !rig.panel.picks.find.aimed(),
        "a caret click on the Summary aims nothing"
    );
    assert!(summary(&mut rig).is_some());
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(
        search(&mut rig),
        (String::new(), false, 0),
        "no letter, chip or aim"
    );
}

#[test]
fn a_summary_opened_after_compare_again_keeps_the_runs_language() {
    let mut rig = on_compare(Vec::new());
    ran(&mut rig);
    rig.click(&VoiceClick::Button(PanelButton::Rerun));
    rig.front = arabic();
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert_eq!(lang(&mut rig), "en", "the run's language");
    aim(&mut rig);
    assert_eq!(
        lang(&mut rig),
        "en",
        "a caret click on the Summary keeps it"
    );
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(lang(&mut rig), "en", "and so does Compare's list");
}

#[test]
fn compares_note_shows_on_its_own_page_never_on_the_summary() {
    let mut rig = on_compare(Vec::new());
    start(&mut rig);
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    assert_eq!(rig.view().unwrap().note, Some(BarHint::Nothing));
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert!(summary(&mut rig).is_some());
    assert_eq!(rig.view().unwrap().note, None, "no band on the Summary");
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(
        rig.view().unwrap().note,
        Some(BarHint::Nothing),
        "back on Compare"
    );
}

#[test]
fn back_returns_compares_list_to_the_page_it_left() {
    let mut rig = on_compare(Vec::new());
    assert!(
        rig.view().unwrap().pages.count > 1,
        "{} models, two pages",
        SIX.len()
    );
    rig.click(&VoiceClick::Page { back: false });
    let left = sheet(&mut rig);
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert_eq!(rig.view().unwrap().pages.at, 0, "the Summary's first page");
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(rig.view().unwrap().pages.at, 1);
    assert_eq!(sheet(&mut rig), left, "the page of models it left");
}
