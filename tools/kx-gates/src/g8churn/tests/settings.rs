//! Tests of G8's churn settings: what they refuse, the shipped rounds, and the keys and Settings it uses.

use super::*;

/// The shipped P3 file, whose `[g8]` holds the churn's settings.
const SHIPPED_P3: &str = include_str!("../../../kx-gates-p3.toml");

#[test]
fn churn_settings_that_churn_nothing_are_refused() {
    assert_eq!(check(&shipped()), Ok(()));
    let bad: [fn(&mut G8); 8] = [
        |g| g.churn_rounds = 0,
        |g| g.churn_growth_mb = 0.0,
        |g| g.churn_growth_mb = f64::INFINITY,
        |g| g.churn_tips.clear(),
        |g| g.churn_tips.push("c-0xFFFF".into()),
        |g| g.churn_median_rounds = 0,
        |g| g.churn_median_rounds = g.churn_rounds / 2 + 1,
        |g| g.churn_tail_rounds = 0,
    ];
    for (i, f) in bad.iter().enumerate() {
        let mut g = shipped();
        f(&mut g);
        assert!(check(&g).is_err(), "case {i}");
    }
}

#[test]
fn the_churn_names_no_theme_button_as_settings_picks_the_theme() {
    let file: toml::Table = SHIPPED_P3.parse().expect("parses");
    let mut g8 = file["g8"].as_table().expect("[g8]").clone();
    assert!(!g8.contains_key("churn_theme"), "no theme button since P13");
    g8.insert("churn_theme".into(), "bar.theme".into());
    let e = toml::Value::Table(g8)
        .try_into::<G8>()
        .expect_err("an unknown key");
    assert!(e.to_string().contains("churn_theme"), "{e}");
}

#[test]
fn the_medians_may_take_half_the_rounds_each_but_no_more() {
    let mut g = shipped();
    g.churn_tail_rounds = g.churn_rounds;
    g.churn_median_rounds = g.churn_rounds / 2;
    assert_eq!(check(&g), Ok(()));
    g.churn_median_rounds += 1;
    let e = check(&g).expect_err("the two ends would share rounds");
    assert!(e.contains("churn_median_rounds"), "{e}");
}

#[test]
fn a_tail_shorter_than_twice_the_median_window_or_longer_than_the_rounds_is_refused() {
    let mut g = shipped();
    g.churn_tail_rounds = 2 * g.churn_median_rounds;
    assert_eq!(check(&g), Ok(()));
    g.churn_tail_rounds -= 1;
    let e = check(&g).expect_err("the tail's two medians would share rounds");
    assert!(e.contains("churn_tail_rounds"), "{e}");
    g.churn_tail_rounds = g.churn_rounds;
    assert_eq!(check(&g), Ok(()));
    g.churn_tail_rounds += 1;
    let e = check(&g).expect_err("a tail longer than the rounds");
    assert!(e.contains("churn_tail_rounds"), "{e}");
}

#[test]
fn the_shipped_churn_runs_forty_rounds_and_judges_its_last_twenty() {
    let g = shipped();
    let rounds = (g.churn_rounds, g.churn_tail_rounds);
    assert_eq!(
        rounds,
        (40, 20),
        "40 rounds; a tail of half keeps the old judge's sensitivity to a steady climb"
    );
}

#[test]
fn the_shipped_churn_warms_up_for_five_rounds_as_memory_settles_over_them() {
    assert_eq!(shipped().churn_warm_rounds, 5, "the owner's choice, P3.md");
}

#[test]
fn the_shipped_churn_compares_the_medians_of_five_rounds_at_each_end() {
    assert_eq!(
        shipped().churn_median_rounds,
        5,
        "the owner's choice, P3.md"
    );
}

#[test]
fn each_hovered_key_has_an_icon_so_its_tip_shows() {
    // A key's tip shows its name when it has an icon (Key.qml); every theme shares icons.toml.
    let icons = Themes::shipped().expect("the tokens read").icons.keys;
    for id in &shipped().churn_tips {
        assert!(icons.contains_key(id), "{id}");
    }
}
