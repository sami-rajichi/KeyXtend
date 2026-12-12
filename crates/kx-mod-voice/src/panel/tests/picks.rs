//! Compare's ticking list (P13.5 design §5, ADR-0072): this PC's ready models start ticked each time Compare opens and
//! cloud ones do not; only ticked models run, hidden by the find row or not, and with no tick nothing runs.

use kx_module_api::Redacted;
use kx_module_api::ports::{BarButton, ComparePick, CompareSheet, ServiceName, SpeechNote};

use super::aim::{aim, arabic};
use super::cloud::put;
use super::*;
use crate::compare::tests::{SET, done};
use crate::models::table;
use crate::services::tests::shipped::{entry, first, model};

/// The local models in the folder, both knowing English; only the second knows Arabic.
pub(super) const LOCALS: [&str; 2] = ["parakeet-v3-q8", "whisper-small-q5km"];

/// English in front, both local models in the folder, the first offered service on with its key, on Compare.
pub(super) fn on_compare() -> Rig {
    let mut rig = Rig::foldered();
    rig.holds(&LOCALS.map(row));
    rig.settings.cloud = true;
    put(&mut rig, "services", &entry(first(), ""));
    rig.keyed.insert(first().id.clone());
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    rig.click(&VoiceClick::Rows(u8::MAX));
    rig
}

/// Compare's ready list as drawn: the shown picks, the ticks on every page and the picks counted.
fn ready(rig: &mut Rig) -> (Vec<ComparePick>, u16, u16) {
    let view = rig.view().unwrap();
    match view.sheet {
        VoiceSheet::Compare(CompareSheet::Ready { picks, models, .. }) => {
            (picks, view.ticked, models)
        }
        other => panic!("not ready: {other:?}"),
    }
}

/// Each shown pick's name, whether it is on this PC, and its tick.
pub(super) fn marks(rig: &mut Rig) -> Vec<(String, bool, bool)> {
    let picks = ready(rig).0.into_iter();
    picks
        .map(|p| (p.name.expose().clone(), p.service.is_none(), p.tick))
        .collect()
}

/// A click on the shown pick named `name`.
pub(super) fn tick(rig: &mut Rig, name: &str) {
    let at = ready(rig).0.iter().position(|p| p.name.expose() == name);
    rig.click(&VoiceClick::Row(u8::try_from(at.unwrap()).unwrap()));
}

/// The language `iso`'s local models in the folder, by name in its order.
pub(super) fn locals(iso: &str) -> Vec<String> {
    let order = table().unwrap().order(iso).rows.into_iter();
    let held = order.filter(|r| LOCALS.contains(&r.id.as_str()));
    held.map(|r| r.name.clone()).collect()
}

/// The first offered service's model `n` by name.
pub(super) fn cloud(n: usize) -> String {
    model(first(), n).name.clone()
}

/// Start with the set text; the run's id.
pub(super) fn start(rig: &mut Rig) -> u32 {
    let out = rig.click(&VoiceClick::Compare {
        set: Redacted::new(SET.to_owned()),
        at: 0,
    });
    match out[..] {
        [Do::Compare(Act::Open { take, .. })] => take,
        _ => panic!("no start: {out:?}"),
    }
}

/// The plan's local models and cloud models, by name.
fn planned(rig: &Rig) -> (Vec<String>, Vec<String>) {
    let plan = rig.panel.compare.plan().unwrap();
    let names = |n: &Redacted<String>| n.expose().clone();
    let local = plan.entrants.iter().map(|e| names(&e.name)).collect();
    (local, plan.clouds.iter().map(|r| names(&r.name)).collect())
}

/// Runs a plan of local models alone to its results, each model's name shown.
fn results(rig: &mut Rig) -> Vec<String> {
    let take = start(rig);
    rig.panel.compare_note(take, SpeechNote::Heard);
    rig.click(&VoiceClick::Bar(BarButton::Stop));
    for _ in 0..=planned(rig).0.len() {
        rig.panel.compare_note(take, done(0, 0));
    }
    match rig.view().unwrap().sheet {
        VoiceSheet::Compare(CompareSheet::Results { rows, .. }) => {
            rows.iter().map(|r| r.name.expose().clone()).collect()
        }
        other => panic!("no results: {other:?}"),
    }
}

#[test]
fn opening_compare_ticks_every_ready_local_model_and_no_cloud_one() {
    let mut rig = on_compare();
    let clouds = first().models.len();
    let local = locals("en").into_iter().map(|n| (n, true, true));
    let cloud = (0..clouds).map(|n| (cloud(n), false, false));
    assert_eq!(marks(&mut rig), local.chain(cloud).collect::<Vec<_>>());
    let (_, ticked, all) = ready(&mut rig);
    assert_eq!((ticked, all), (2, u16::try_from(2 + clouds).unwrap()));
}

#[test]
fn an_unticked_local_model_does_not_run_and_the_results_list_only_what_ran() {
    let mut rig = on_compare();
    let [first_local, second] = <[String; 2]>::try_from(locals("en")).unwrap();
    tick(&mut rig, &first_local);
    let ran = results(&mut rig);
    assert_eq!(planned(&rig), (vec![second.clone()], Vec::new()));
    assert_eq!(ran, [second]);
}

#[test]
fn a_ticked_cloud_model_alone_runs_once_every_local_is_unticked() {
    let mut rig = on_compare();
    for name in locals("en").iter().chain([&cloud(0)]) {
        tick(&mut rig, name);
    }
    start(&mut rig);
    assert_eq!(planned(&rig), (Vec::new(), vec![cloud(0)]));
}

#[test]
fn with_no_tick_start_does_nothing_and_the_count_says_0() {
    let mut rig = on_compare();
    for name in locals("en") {
        tick(&mut rig, &name);
    }
    assert_eq!(ready(&mut rig).1, 0);
    let set = VoiceClick::Compare {
        set: Redacted::new(SET.to_owned()),
        at: 0,
    };
    assert!(rig.click(&set).is_empty());
    assert!(rig.panel.compare.plan().is_none());
}

#[test]
fn the_find_row_narrows_the_picks_and_a_ticked_one_it_hides_still_runs_and_counts() {
    let mut rig = on_compare();
    let ServiceName::Named(service) = first().shown() else {
        panic!("the first offered service is named");
    };
    rig.with(|p, f| p.find_write(&service, f));
    let (picks, ticked, all) = ready(&mut rig);
    assert!(picks.iter().all(|p| p.service == Some(first().shown())));
    assert_eq!((picks.len(), ticked), (first().models.len(), 2));
    tick(&mut rig, &cloud(0));
    let (_, ticked, counted) = ready(&mut rig);
    assert_eq!((ticked, counted), (3, all), "a hidden tick counts");
    start(&mut rig);
    assert_eq!(planned(&rig), (locals("en"), vec![cloud(0)]));
}

#[test]
fn a_chip_or_text_change_keeps_the_ticks_and_goes_to_page_one() {
    let mut rig = on_compare();
    rig.click(&VoiceClick::Rows(1));
    let next = VoiceClick::Page { back: false };
    rig.click(&next);
    rig.click(&next);
    rig.click(&VoiceClick::Row(0));
    let ticks = rig.panel.ticks.clone();
    assert_eq!(
        (ticks.len(), rig.panel.at),
        (3, 2),
        "a cloud model ticked on page 3"
    );
    let word = locals("en")[1]
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned();
    for change in [THIS_PC, ALL] {
        rig.click(&next);
        rig.click(&VoiceClick::Chip(change));
        rig.view();
        assert_eq!(
            (&rig.panel.ticks, rig.panel.at),
            (&ticks, 0),
            "chip {change}"
        );
    }
    rig.click(&next);
    rig.with(|p, f| p.find_write(&word, f));
    rig.view();
    assert_eq!((&rig.panel.ticks, rig.panel.at), (&ticks, 0), "a text");
}

#[test]
fn a_new_language_not_aimed_ticks_its_locals_and_an_aimed_line_keeps_the_held_picks() {
    let mut rig = on_compare();
    let english = rig.front.clone();
    tick(&mut rig, &locals("en")[0]);
    tick(&mut rig, &cloud(0));
    rig.front = arabic();
    let ar = marks(&mut rig);
    assert!(ar.iter().all(|(_, local, tick)| local == tick), "{ar:?}");
    assert_eq!(ar.iter().filter(|m| m.1).count(), locals("ar").len());
    rig.front = english;
    tick(&mut rig, &locals("en")[0]);
    aim(&mut rig);
    rig.front = arabic();
    let held = marks(&mut rig);
    assert_eq!(rig.view().unwrap().lang.iso, "en", "held while aimed");
    let want = locals("en").into_iter().zip([false, true]);
    assert!(want.map(|(n, t)| (n, true, t)).all(|m| held.contains(&m)));
    start(&mut rig);
    let plan = rig.panel.compare.plan().unwrap();
    assert_eq!(
        (plan.lang.as_str(), planned(&rig).0),
        ("en", vec![locals("en")[1].clone()])
    );
    rig.click(&VoiceClick::Button(PanelButton::Cancel));
    assert_eq!(marks(&mut rig), held, "Cancel keeps the run's list");
}

#[test]
fn back_from_the_results_keeps_the_ticks_and_from_home_the_locals_tick_again() {
    let mut rig = on_compare();
    tick(&mut rig, &locals("en")[0]);
    let ticks = rig.panel.ticks.clone();
    results(&mut rig);
    rig.click(&VoiceClick::Row(0));
    rig.click(&VoiceClick::Button(PanelButton::Rerun));
    rig.view();
    assert_eq!(rig.panel.ticks, ticks, "Compare again");
    rig.click(&VoiceClick::Button(PanelButton::Back));
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    let local = |(_, local, tick): &(String, bool, bool)| local == tick;
    assert!(marks(&mut rig).iter().all(local), "from Home");
}

#[test]
fn debug_prints_show_no_typed_find_text_or_model_name() {
    let mut rig = on_compare();
    tick(&mut rig, &cloud(0));
    aim(&mut rig);
    rig.with(|p, f| p.find_write(TYPED, f));
    let typed = rig.view();
    start(&mut rig);
    let recording = rig.view();
    let names = locals("en").into_iter().chain([cloud(0)]);
    let shown = format!("{typed:?}{recording:?}{:?}", rig.panel);
    for hidden in names.chain([TYPED.to_owned()]) {
        assert!(!shown.contains(&hidden), "{hidden} in {shown}");
    }
}

#[test]
fn a_folder_made_while_compare_shows_leaves_its_find_row_as_it_was() {
    let mut rig = Rig::new();
    rig.with(|p, f| p.download_for("en", f));
    let out = rig.click(&VoiceClick::Confirm(true));
    let [Do::Make(dir)] = &out[..] else {
        panic!("no folder made: {out:?}");
    };
    rig.click(&VoiceClick::Button(PanelButton::Back));
    rig.click(&VoiceClick::Open(VoiceTab::Compare));
    rig.with(|p, f| p.find_write(TYPED, f));
    let find = |rig: &mut Rig| match rig.view().unwrap().sheet {
        VoiceSheet::Compare(CompareSheet::Ready { find, .. }) => find,
        other => panic!("not ready: {other:?}"),
    };
    let typed = find(&mut rig);
    rig.panel.made(&dir.clone(), Ok(()));
    assert_eq!(find(&mut rig), typed, "All and the search kept");
}

#[test]
fn a_tick_on_a_pick_gone_from_the_list_no_longer_counts() {
    let mut rig = on_compare();
    tick(&mut rig, &cloud(0));
    rig.keyed.clear();
    assert_eq!(ready(&mut rig).1, 2, "the local ones alone");
}
