//! A Compare run keeps its plan's language (ADR-0072): its results, the language they name and Use act for it whatever
//! the find line or the layout does after Start, which lets the line go, and its list keeps it after Rerun or Cancel
//! until Compare is left or the line aimed again. The device line names the first ticked model's, and Compare's
//! chip and results leave the Models page's folder question and line alone.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    BarButton, CardId, CloudNote, CompareSheet, DeviceKind, DeviceLabel, DeviceName, Hundredths,
    ModelChip, PanelLine, SpeechNote, Verdict,
};

use super::aim::{aim, arabic};
use super::cloud::apply;
use super::picks::{LOCALS, cloud, locals, marks, on_compare, start, tick};
use super::*;
use crate::compare::tests::done;
use crate::counts::Checked;
use crate::panel::rig::card;
use crate::services::tests::shipped::{first, pick};
use crate::settings::PICKS;

/// A card's free memory, roomy enough for the local models.
const CARD_MB: u32 = 4_096;
/// How much faster the card wrote its check than the processor, in hundredths.
const GAIN: u32 = 300;

/// Hears run `take` and lets each of its models write it, local ones first, then the cloud ones; the results show.
fn finish(rig: &mut Rig, take: u32) {
    rig.panel.compare_note(take, SpeechNote::Heard);
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    let plan = rig.panel.compare.plan().unwrap();
    let (local, clouds) = (plan.entrants.len(), plan.clouds.len());
    for _ in 0..=local {
        rig.panel.compare_note(take, done(0, 0));
    }
    for at in 0..clouds {
        rig.panel.compare_net(take, at, CloudNote::Done, 0, None);
    }
}

/// Use on the first result from this PC, or from the cloud when `cloud`; the effects it gives.
fn used(rig: &mut Rig, cloud: bool) -> Vec<Do> {
    let VoiceSheet::Compare(CompareSheet::Results { rows, .. }) = rig.view().unwrap().sheet else {
        panic!("no results");
    };
    let at = rows
        .iter()
        .position(|r| r.cloud.is_some() == cloud)
        .unwrap();
    rig.click(&VoiceClick::Row(u8::try_from(at).unwrap()));
    rig.click(&VoiceClick::Button(PanelButton::Use))
}

/// The pick a local Use writes for `iso`.
fn local_pick(out: &[Do], iso: &str) -> Option<String> {
    let [Do::Set(PICKS, picks)] = out else {
        panic!("no pick written: {out:?}");
    };
    picks.get(iso).and_then(|v| v.as_str()).map(str::to_owned)
}

#[test]
fn a_run_planned_aimed_on_arabic_keeps_arabic_for_its_results_and_use_after_a_click_on_the_line() {
    let mut rig = on_compare();
    held_arabic(&mut rig);
    let take = start(&mut rig);
    aim(&mut rig);
    finish(&mut rig, take);
    assert_eq!(
        rig.view().unwrap().lang.iso,
        "ar",
        "the results name Arabic"
    );
    let local = used(&mut rig, false);
    assert_eq!(local_pick(&local, "ar").as_deref(), Some(LOCALS[1]));
    let out = used(&mut rig, true);
    apply(&mut rig, &out);
    assert_eq!(rig.settings.picks["ar"], pick(first(), 0));
}

#[test]
fn a_layout_change_during_a_run_leaves_its_results_and_use_on_the_runs_language() {
    let mut rig = on_compare();
    let take = start(&mut rig);
    rig.front = arabic();
    assert_eq!(rig.view().unwrap().lang.iso, "en", "while it records");
    finish(&mut rig, take);
    assert_eq!(rig.view().unwrap().lang.iso, "en", "its results");
    let out = used(&mut rig, false);
    let both = (local_pick(&out, "en").is_some(), local_pick(&out, "ar"));
    assert_eq!(both, (true, None));
}

#[test]
fn a_click_on_the_find_line_while_compare_runs_changes_nothing() {
    let mut rig = on_compare();
    start(&mut rig);
    let before = rig.view();
    aim(&mut rig);
    assert_eq!(rig.view(), before);
    assert!(!rig.panel.picks.find.aimed());
}

#[test]
fn start_lets_the_find_line_go_so_the_keyboard_hears_no_search() {
    let mut rig = on_compare();
    aim(&mut rig);
    rig.with(|p, f| p.find_write(TYPED, f));
    let search = Some(PanelLine::Search(Redacted::new(TYPED.to_owned())));
    assert_eq!(rig.with(|p, f| p.line(f)), search);
    start(&mut rig);
    assert_eq!(rig.with(|p, f| p.line(f)), Some(PanelLine::None));
    assert!(!rig.panel.picks.find.aimed());
}

#[test]
fn while_compare_records_its_picks_are_the_plan_whole_and_a_chip_click_changes_nothing() {
    let mut rig = on_compare();
    tick(&mut rig, &cloud(0));
    rig.with(|p, f| p.find_write(&cloud(0), f));
    assert_eq!(marks(&mut rig).len(), 1, "the search hides the locals");
    start(&mut rig);
    let names: Vec<_> = marks(&mut rig).into_iter().map(|m| m.0).collect();
    assert_eq!(names, [locals("en"), vec![cloud(0)]].concat());
    let VoiceSheet::Compare(CompareSheet::Ready { find, .. }) = rig.view().unwrap().sheet else {
        panic!("not ready");
    };
    assert_eq!(find, None, "no find row while it records");
    let before = rig.view();
    rig.click(&VoiceClick::Chip(THIS_PC));
    assert_eq!(rig.view(), before, "no chip is drawn");
}

/// The device the ready sheet names.
fn device(rig: &mut Rig) -> DeviceLabel {
    match rig.view().unwrap().sheet {
        VoiceSheet::Compare(CompareSheet::Ready { device, .. }) => device,
        other => panic!("not ready: {other:?}"),
    }
}

#[test]
fn the_device_line_names_the_first_ticked_local_models_device() {
    let mut rig = on_compare();
    let gpu = card(CARD_MB);
    let DeviceKind::Card(id) = gpu.kind.clone() else {
        panic!("a card");
    };
    rig.devices.push(gpu.clone());
    let check = passed(&mut rig, id);
    rig.checks.put(check);
    let on_card = DeviceLabel::Auto(DeviceName::Card(gpu.name));
    assert_eq!(
        device(&mut rig),
        on_card,
        "the first model, checked on the card"
    );
    tick(&mut rig, &locals("en")[0]);
    let cpu = DeviceLabel::Auto(DeviceName::Cpu);
    assert_eq!(device(&mut rig), cpu, "the second model, not checked");
    tick(&mut rig, &locals("en")[1]);
    tick(&mut rig, &cloud(0));
    assert_eq!(device(&mut rig), cpu, "no local model ticked");
}

/// A check the first local model passed on card `id` with English's clip.
fn passed(rig: &mut Rig, id: CardId) -> Checked {
    Checked {
        card: id,
        driver: card(CARD_MB).driver,
        model: row(LOCALS[0]).print,
        lang: Some(rig.front.iso.clone()),
        verdict: Verdict::Passed {
            gain: Hundredths(GAIN),
        },
        day: rig.with(|_, f| f.now.date),
    }
}

#[test]
fn a_chip_on_compare_leaves_the_models_pages_folder_question() {
    let mut rig = on_compare();
    rig.panel.offer = Some(LOCALS[0].to_owned());
    rig.panel.find.open_on(ModelChip::All);
    rig.click(&VoiceClick::Chip(THIS_PC));
    assert_eq!(rig.panel.offer.as_deref(), Some(LOCALS[0]));
}

/// Aimed on Arabic with English in front, the first cloud model ticked too: the list as Start would run it.
fn held_arabic(rig: &mut Rig) -> Vec<(String, bool, bool)> {
    let english = rig.front.clone();
    rig.front = arabic();
    aim(rig);
    rig.front = english;
    tick(rig, &cloud(0));
    marks(rig)
}

/// The language the panel names.
fn lang(rig: &mut Rig) -> String {
    rig.view().unwrap().lang.iso
}

#[test]
fn rerun_after_a_held_language_run_keeps_its_list_and_ticks_until_the_line_is_aimed_again() {
    let mut rig = on_compare();
    let list = held_arabic(&mut rig);
    let take = start(&mut rig);
    finish(&mut rig, take);
    rig.click(&VoiceClick::Button(PanelButton::Rerun));
    assert_eq!((marks(&mut rig), lang(&mut rig)), (list, "ar".to_owned()));
    aim(&mut rig);
    assert_eq!(lang(&mut rig), "ar", "the line holds the list as it stands");
    aim(&mut rig);
    assert_eq!(lang(&mut rig), "en", "let go, the list follows the layout");
}

#[test]
fn leaving_compare_after_a_run_lets_its_language_go_and_ticks_the_locals_in_front() {
    let mut rig = on_compare();
    held_arabic(&mut rig);
    let take = start(&mut rig);
    finish(&mut rig, take);
    rig.click(&VoiceClick::Button(PanelButton::Rerun));
    rig.click(&VoiceClick::Button(PanelButton::Back));
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    assert_eq!(lang(&mut rig), "en");
    let marks = marks(&mut rig);
    assert!(
        marks.iter().all(|(_, local, tick)| local == tick),
        "{marks:?}"
    );
}

#[test]
fn a_download_from_compares_results_leaves_the_models_line_free_to_aim() {
    let mut rig = on_compare();
    let take = start(&mut rig);
    finish(&mut rig, take);
    rig.with(|p, f| p.download_for("en", f));
    assert_eq!(rig.panel.page(), Some(Page::Tab(VoiceTab::Models)));
    aim(&mut rig);
    assert!(rig.panel.find.aimed());
}
