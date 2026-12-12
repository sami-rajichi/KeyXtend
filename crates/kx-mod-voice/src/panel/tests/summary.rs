//! Compare's Summary through the panel (Compare texts design, decision 3): its button acts on Compare's set text and
//! results only for a language with texts, each model the language's order offers and each file of the user's own adds
//! up its texts best first, a page at a time, none read says so, and Back returns to Compare as it was.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CompareSheet, Date, Fingerprint, PanelButton, SummaryRow, VoiceClick, VoiceSheet, VoiceTab,
};

use super::super::rig::{READS, Rig, model_file, row};
use super::aim::arabic;
use super::texts::german;
use crate::compare::tests::SET;
use crate::counts::{Board, Score};

mod ways;

/// Six models English's order offers, in the folder.
const SIX: [&str; 6] = [
    "parakeet-v3-q8",
    "whisper-small-q5km",
    "cohere-2-q8",
    "cohere-2-nano-q8",
    "whisper-turbo-q5km",
    "whisper-large-v3-q5km",
];

/// The user's own model file, which the table does not list, and its size.
const OWN: &str = "Mon-Modele.bin";
const OWN_BYTES: u64 = 1_000;

/// Model `print`'s numbers: `wrong` of 20 words, 900 ms and 800 MB.
fn score(print: Fingerprint, wrong: u16) -> Score {
    Score {
        model: print,
        wrong: Some(wrong),
        words: 20,
        wait_ms: 900,
        mb: 800,
    }
}

/// A run of text `text` in `lang` with `scores`.
fn run(lang: &str, text: u8, scores: Vec<Score>) -> Board {
    Board {
        lang: lang.into(),
        text,
        day: Date::new(2026, 12, 1).unwrap(),
        auto: true,
        card: None,
        scores,
    }
}

/// English in front, `SIX` in the folder and `runs` kept, on Compare.
fn on_compare(runs: Vec<Board>) -> Rig {
    let mut rig = Rig::foldered();
    rig.holds(&SIX.map(row));
    for board in runs {
        rig.scores.put(board);
    }
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    rig
}

/// The Compare page as shown.
fn sheet(rig: &mut Rig) -> CompareSheet {
    match rig.view().unwrap().sheet {
        VoiceSheet::Compare(sheet) => sheet,
        other => panic!("not Compare: {other:?}"),
    }
}

/// The Summary's shown rows, or `None` on another of Compare's pages.
fn summary(rig: &mut Rig) -> Option<Vec<SummaryRow>> {
    match sheet(rig) {
        CompareSheet::Summary { rows } => Some(rows),
        _ => None,
    }
}

/// The Summary's shown names.
fn names(rig: &mut Rig) -> Vec<String> {
    let rows = summary(rig).unwrap_or_default();
    rows.iter().map(|r| r.name.expose().clone()).collect()
}

/// The Summary button acts now.
fn offered(rig: &mut Rig) -> bool {
    rig.view().unwrap().acts.contains(&PanelButton::Summary)
}

/// The set text Compare's page picked.
fn picked(rig: &mut Rig) -> Option<u8> {
    match sheet(rig) {
        CompareSheet::Ready { text, .. } => text,
        other => panic!("not Compare's set text: {other:?}"),
    }
}

/// The folder holds `SIX` and the user's own file `OWN`, all read.
fn with_own(rig: &mut Rig) {
    let rows = SIX.map(row);
    let files = rows.iter().map(|r| model_file(&r.file, r.bytes));
    rig.scan(files.chain([model_file(OWN, OWN_BYTES)]).collect());
    for r in rows {
        rig.print(&r.file, r.bytes, r.print);
    }
    rig.print(OWN, OWN_BYTES, own());
}

/// The fingerprint of the user's own file.
fn own() -> Fingerprint {
    Fingerprint::new([7; Fingerprint::BYTES])
}

#[test]
fn the_summary_acts_on_compare_only_for_a_language_with_texts() {
    let mut rig = on_compare(Vec::new());
    assert!(offered(&mut rig));
    assert!(
        rig.click(&VoiceClick::Button(PanelButton::Summary))
            .is_empty()
    );
    assert_eq!(summary(&mut rig), Some(Vec::new()), "none read yet");
    assert!(!offered(&mut rig), "not on the Summary itself");
    let mut rig = on_compare(Vec::new());
    rig.front = german();
    assert!(!offered(&mut rig));
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert!(summary(&mut rig).is_none(), "no Summary");
}

#[test]
fn each_offered_model_adds_up_its_texts_best_first() {
    let [parakeet, small] = [SIX[0], SIX[1]].map(|id| row(id).print);
    let runs = vec![
        run("en", 0, vec![score(parakeet, 4), score(small, 1)]),
        run("en", 2, vec![score(parakeet, 2)]),
        run(
            "en",
            1,
            vec![score(Fingerprint::new([9; Fingerprint::BYTES]), 0)],
        ),
        run("ar", 0, vec![score(parakeet, 0)]),
    ];
    let mut rig = on_compare(runs);
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    let named = |id: &str, wrong, words, read| SummaryRow {
        name: Redacted::new(row(id).name.clone()),
        wrong,
        words,
        wait_ms: 900,
        mb: 800,
        read,
        of: READS,
    };
    let want = [named(SIX[1], 1, 20, 1), named(SIX[0], 6, 40, 2)];
    assert_eq!(
        summary(&mut rig).unwrap(),
        want,
        "a print neither the order nor the folder names drops out"
    );
    rig.front = arabic();
    assert!(
        names(&mut rig).is_empty(),
        "Arabic's order offers no Parakeet"
    );
}

#[test]
fn a_file_of_the_users_own_shows_after_the_orders_models_until_it_goes() {
    let parakeet = row(SIX[0]).print;
    let mut rig = on_compare(vec![run(
        "en",
        0,
        vec![score(own(), 2), score(parakeet, 2)],
    )]);
    with_own(&mut rig);
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    let both = [row(SIX[0]).name.clone(), OWN.to_owned()];
    assert_eq!(
        names(&mut rig),
        both,
        "named by its file, after the order's models"
    );
    rig.holds(&SIX.map(row));
    assert_eq!(
        names(&mut rig),
        both[..1],
        "gone from the folder, gone from the Summary"
    );
}
#[test]
fn six_models_make_two_pages_of_five() {
    let prints = SIX.map(|id| row(id).print);
    let scores = (0..)
        .zip(prints)
        .map(|(wrong, p)| score(p, wrong))
        .collect();
    let mut rig = on_compare(vec![run("en", 0, scores)]);
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    let shown: Vec<String> = SIX.iter().map(|id| row(id).name.clone()).collect();
    assert_eq!(names(&mut rig), shown[..5]);
    let pages = rig.view().unwrap().pages;
    assert_eq!((pages.at, pages.count), (0, 2));
    rig.click(&VoiceClick::Page { back: false });
    assert_eq!(names(&mut rig), shown[5..]);
}

#[test]
fn back_returns_to_compare_with_its_ticks_and_text() {
    let mut rig = on_compare(Vec::new());
    rig.click(&VoiceClick::Text(3));
    rig.click(&VoiceClick::Row(0));
    let ready = sheet(&mut rig);
    let ticked = rig.view().unwrap().ticked;
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    assert!(rig.click(&VoiceClick::Button(PanelButton::Back)).is_empty());
    assert_eq!(rig.panel.page(), Some(super::Page::Tab(VoiceTab::Compare)));
    assert_eq!(
        sheet(&mut rig),
        ready,
        "the set text and the picks as they were"
    );
    assert_eq!(rig.view().unwrap().ticked, ticked);
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(rig.panel.page(), Some(super::Page::Home));
}

#[test]
fn while_the_summary_shows_start_and_a_text_tap_do_nothing() {
    let mut rig = on_compare(Vec::new());
    let before = picked(&mut rig);
    let round = rig.round;
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    let set = Redacted::new(SET.to_owned());
    assert!(
        rig.click_at(round, &VoiceClick::Compare { set, at: 0 })
            .is_empty()
    );
    rig.click(&VoiceClick::Text(2));
    assert!(summary(&mut rig).is_some());
    assert!(rig.panel.compare().plan().is_none(), "no run");
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(picked(&mut rig), before, "the text picked before");
}

#[test]
fn a_language_with_no_texts_closes_the_summary() {
    let mut rig = on_compare(Vec::new());
    let english = rig.front.clone();
    rig.click(&VoiceClick::Button(PanelButton::Summary));
    rig.front = german();
    assert!(matches!(
        sheet(&mut rig),
        CompareSheet::Ready { text: None, .. }
    ));
    rig.front = english;
    assert!(
        summary(&mut rig).is_none(),
        "Compare's set text, not the Summary"
    );
}
