//! Tests of what a run would take and how long it would need, from the shipped table.

use super::*;
use crate::shots::table::tests::shipped;

const PACE: Pace = Pace {
    go: 1000,
    click: 150,
    hold: 1500,
};

fn ask(only: &[&str], langs: &[&str], keep: bool) -> Ask {
    let own = |l: &[&str]| l.iter().map(|s| (*s).to_string()).collect();
    Ask {
        only: own(only),
        langs: own(langs),
        keep: keep.then(|| "out".into()),
        ..Ask::default()
    }
}

/// The names of the shipped pictures that are taken once for every language.
fn once(table: &Shots) -> Vec<&str> {
    let shots = table.scene.iter().flat_map(|s| &s.shot);
    let once = shots.filter(|s| s.once);
    once.map(|s| s.name.as_str()).collect()
}

#[test]
fn a_full_run_takes_every_shot_in_each_look_and_language() {
    let table = shipped();
    let plan = Plan::new(&table, &ask(&[], &[], true), PACE).expect("a plan");
    let (all, once) = (table.names().count(), once(&table).len());
    assert_eq!((all, once), (170, 38));
    assert_eq!(plan.count(), (all - once) * 6 + once * 2);
    let counts = (plan.jobs.len(), plan.zooms().count());
    assert_eq!(counts, (table.scene.len(), table.zoom.len()));
    let bare = Plan::new(&table, &ask(&[], &[], false), PACE).expect("a plan");
    assert!(
        bare.jobs.iter().all(|j| j.stills.is_empty()),
        "no folder, no stills"
    );
}

#[test]
fn every_zoom_can_be_taken_in_one_run_that_the_mouse_guard_lets_go_on() {
    let table = shipped();
    let limit = crate::config::load().expect("settings").mouse_guard;
    for zoom in &table.zoom {
        let scenes = table.scene.iter().filter(|s| s.zoom == zoom.name);
        let names: Vec<_> = scenes.map(|s| s.name.as_str()).collect();
        let plan = Plan::new(&table, &ask(&names, &[], true), PACE).expect("a plan");
        assert!(plan.ms < limit.limit_ms, "{}: {}", zoom.name, plan.said());
    }
}

#[test]
fn one_shot_in_one_language_plays_one_scene_in_one_zoom() {
    let table = shipped();
    let plan = Plan::new(&table, &ask(&["mouse-settings-next"], &["ar"], false), PACE);
    let plan = plan.expect("a plan");
    assert_eq!(
        (plan.count(), plan.jobs.len(), plan.langs[0].name.as_str()),
        (2, 1, "ar")
    );
    assert_eq!(
        plan.jobs[0].shots.len(),
        1,
        "not the other shots of its scene"
    );
    let zooms: Vec<_> = plan.zooms().map(|z| z.name.as_str()).collect();
    assert_eq!(zooms, ["panel"]);
}

/// What `plan` takes in its language `n`, in the order it is played.
fn names(plan: &Plan, n: usize) -> Vec<String> {
    let jobs = plan.zooms().flat_map(|z| plan.jobs_in(z, n));
    let jobs: Vec<_> = jobs.collect();
    let names = jobs.iter().flat_map(|j| j.names());
    names.map(str::to_string).collect()
}

#[test]
fn a_scene_without_a_word_is_played_in_the_first_language_alone() {
    let table = shipped();
    let plan = Plan::new(&table, &ask(&[], &[], true), PACE).expect("a plan");
    let once = once(&table);
    assert_eq!(plan.told()["once"], json!(once));
    let first = names(&plan, 0);
    assert!(once.iter().all(|n| first.contains(&(*n).to_string())));
    for later in [1, 2] {
        let names = names(&plan, later);
        assert!(!names.iter().any(|n| once.contains(&n.as_str())));
        assert!(
            !names.contains(&"ring-half".to_string()),
            "nor its other moments"
        );
        assert!(names.contains(&"mouse-ctrl-key".to_string()));
    }

    let alone = |langs: &[&str]| {
        let plan = Plan::new(&table, &ask(&["mouse-rclick-key"], langs, false), PACE);
        let plan = plan.expect("a plan");
        (plan.count(), plan.ms)
    };
    assert_eq!(
        alone(&["ar"]),
        alone(&[]),
        "the other languages are not even spoken"
    );
}

#[test]
fn a_folder_takes_the_scenes_other_moments_along() {
    let table = shipped();
    let plan = Plan::new(&table, &ask(&["mouse-ring"], &[], true), PACE).expect("a plan");
    assert_eq!(plan.jobs[0].stills.len(), 4);
    let still = Plan::new(&table, &ask(&["ring-full"], &[], true), PACE).expect("a plan");
    assert_eq!((still.jobs[0].stills.len(), still.count()), (1, 0));
    let none = Plan::new(&table, &ask(&["ring-full"], &[], false), PACE);
    assert!(none.expect_err("no folder").contains("--keep"));
}

#[test]
fn a_name_there_is_not_is_told_with_those_there_are() {
    let table = shipped();
    let why = |a: &Ask| Plan::new(&table, a, PACE).expect_err("unknown");
    assert!(why(&ask(&["none"], &[], false)).contains("mouse-ring"));
    assert!(why(&ask(&[], &["de"], false)).contains("en, fr, ar"));
}

#[test]
fn a_click_again_counts_its_wait_each_time() {
    let table = shipped();
    let scene = table.scene.iter().find(|s| s.name == "settings-rows");
    let mut scene = scene.expect("the scene").clone();
    let with = scene_ms(&scene, &table, PACE);
    scene.steps.retain(|s| !matches!(s, Step::Again(_)));
    let each = table.time.again_ms + PACE.click;
    assert_eq!(with - scene_ms(&scene, &table, PACE), 14 * each);
}
