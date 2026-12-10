//! Tests of `g8 lang`'s judgement and summary line from made-up readings.

use kx_module_api::ports::LayoutId;

use super::*;
use crate::g8lang::plan::plan;

const EN: LayoutId = LayoutId::new(0x0409_0409);
const FR: LayoutId = LayoutId::new(0x040C_040C);
const AR: LayoutId = LayoutId::new(0x1C01_1C01);
const IDS: [LayoutId; 3] = [EN, FR, AR];

/// `[g8_lang]` with three languages, 30 switches and a 5 MB limit.
fn cfg() -> G8Lang {
    G8Lang {
        langs: ["en", "fr", "ar"].map(String::from).to_vec(),
        switches: 30,
        settle_ms: 1,
        give_back_margin_ms: 1,
        growth_mb: 5.0,
        panel_wait_ms: 1,
    }
}

/// A reading of `mb` working set and commit.
fn mem(mb: f64) -> Memory {
    Memory {
        working_mb: mb,
        commit_mb: mb,
    }
}

/// 30 switches read as `commit(at)`.
fn switched(commit: impl Fn(usize) -> f64) -> Vec<Switched> {
    let each = plan(3, 30).into_iter().map(|s| Switched {
        at: s.at,
        lang: s.lang,
        memory: mem(commit(s.at)),
    });
    each.collect()
}

/// One check per language, the keyboard showing Arabic on the checks in `behind`.
fn checks(behind: &[usize]) -> Vec<Checked> {
    let each = IDS.iter().enumerate().map(|(i, &want)| Checked {
        check: i + 1,
        want,
        shown: Some(if behind.contains(&(i + 1)) { AR } else { want }),
    });
    each.collect()
}

/// A run read before at 10 MB, climbing 1 MB a switch for the first round, then by `per` MB a switch.
fn ran(per: f64, behind: &[usize]) -> Ran {
    let commit = |at: usize| {
        let after = f64::from(u32::try_from(at.saturating_sub(3)).expect("few"));
        10.0 + f64::from(u32::try_from(at.min(3)).expect("few")) + after * per
    };
    Ran {
        cold: mem(8.0),
        before: mem(10.0),
        switches: switched(commit),
        look: Ok([mem(20.0), mem(23.0), mem(21.0), mem(20.5)]),
        theme_back: true,
        clip: Ok([mem(20.5), mem(22.0), mem(20.6)]),
        checks: Ok(checks(behind)),
    }
}

#[test]
fn each_languages_first_switch_costs_its_reading_less_the_one_before() {
    let r = ran(0.1, &[]);
    let got: Vec<(usize, usize, f64)> = firsts(&r)
        .iter()
        .map(|f| (f.at, f.lang, f.cost.commit_mb))
        .collect();
    assert_eq!(got, [(1, 0, 1.0), (2, 1, 1.0), (3, 2, 1.0)]);
}

#[test]
fn the_growth_runs_from_the_end_of_the_first_round_to_the_last_switch() {
    let g = growth(&ran(0.1, &[]).switches, 3).expect("switches follow the first round");
    assert!(
        (g.commit_mb - 2.7).abs() < 1e-9,
        "27 switches of 0.1 MB: {g:?}"
    );
    assert!(
        part(&cfg(), &ran(0.1, &[]).switches).pass,
        "2.7 MB is under 5"
    );
    assert!(
        !part(&cfg(), &ran(0.2, &[]).switches).pass,
        "5.4 MB is over 5"
    );
    let first_round = &ran(0.1, &[]).switches[..3];
    assert_eq!(
        growth(first_round, 3),
        None,
        "nothing follows the first round"
    );
    assert!(
        !part(&cfg(), first_round).pass,
        "an unread growth never passes"
    );
}

#[test]
fn each_reading_is_one_json_line_with_its_step() {
    let v = reading("switch 4", mem(12.5));
    assert_eq!(v["gate"], "G8");
    assert_eq!(v["part"], LANG);
    assert_eq!(v["step"], "switch 4");
    assert_eq!(v["memory"]["commit_mb"], 12.5);
}

#[test]
fn the_summary_names_cold_first_switches_growth_lags_look_and_panel() {
    let mut r = ran(0.1, &[2]);
    r.clip = Err("the clipboard panel did not open within 3000 ms".to_string());
    let v = summary(&cfg(), &r);
    assert_eq!(v["step"], SUMMARY);
    assert_eq!(v[COLD]["commit_mb"], 8.0);
    assert_eq!(v["first_switch"][1]["lang"], "fr");
    assert_eq!(v["first_switch"][1]["cost"]["commit_mb"], 1.0);
    assert_eq!(v["parts"][0]["name"], PART);
    assert_eq!(v["parts"][0]["pass"], true);
    assert_eq!(v["switches"][29]["lang"], "ar");
    assert!(
        v["switches"][0].get("behind").is_none(),
        "the rotation checks no layout"
    );
    assert_eq!(v["layout_behind"], 1);
    let lag = &v["behind_at"][0];
    assert_eq!(lag["check"], 2);
    assert_eq!(lag["want"], FR.to_string(), "the layout switched to");
    assert_eq!(lag["shown"], AR.to_string(), "the one the keys named");
    assert_eq!(
        v["look"][LOOK[1]]["commit_mb"], 23.0,
        "Settings open on Look"
    );
    assert_eq!(v["theme_back"], true);
    assert!(
        v["clip"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("clipboard"))
    );
}

#[test]
fn a_check_pass_that_broke_counts_no_lag() {
    let mut r = ran(0.1, &[]);
    r.checks = Err("the keyboard is not shown".to_string());
    let v = summary(&cfg(), &r);
    assert!(v["layout_behind"].is_null(), "unread, not 0");
    assert!(
        v["checks"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("keyboard"))
    );
}

#[test]
fn the_verdict_passes_a_whole_run_under_the_limit_and_nothing_else() {
    let whole = ran(0.1, &[2]);
    assert_eq!(
        verdict(&cfg(), &whole, true),
        true,
        "a lag is reported, not judged"
    );
    assert_eq!(
        verdict(&cfg(), &whole, false),
        false,
        "the copy or layout did not end well"
    );
    assert_eq!(
        verdict(&cfg(), &ran(0.2, &[]), true),
        false,
        "edge 19 failed"
    );
    let mut cut = ran(0.1, &[]);
    cut.clip = Err("the clipboard panel did not open within 3000 ms".to_string());
    assert_eq!(verdict(&cfg(), &cut, true), crate::out::PARTIAL);
    let mut unchecked = ran(0.1, &[]);
    unchecked.checks = Err("no keyboard".to_string());
    assert_eq!(verdict(&cfg(), &unchecked, true), crate::out::PARTIAL);
}

#[test]
fn a_look_step_that_left_the_owners_theme_changed_fails_and_one_that_kept_it_is_partial() {
    let mut kept = ran(0.1, &[]);
    kept.look = Err("picked 1 of 2 theme cards; the owner's theme is back".to_string());
    assert_eq!(verdict(&cfg(), &kept, true), crate::out::PARTIAL);
    let mut left = kept.clone();
    left.theme_back = false;
    assert_eq!(
        verdict(&cfg(), &left, true),
        false,
        "the owner's theme moved"
    );
}
