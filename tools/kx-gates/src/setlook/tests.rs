//! Tests of the Settings theme route: its plan, its steps through a fake window, and what it says after a failure.

use std::cell::RefCell;

use kx_theme::Themes;

use super::*;

/// Theme ids as the shipped themes might list them.
fn made(ids: &[&str]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

#[test]
fn a_cycle_picks_each_shipped_theme_once_and_ends_on_the_owners() {
    let all = made(&["native", "et66", "dolch"]);
    assert_eq!(
        cycle(&all, "native"),
        Ok(made(&["et66", "dolch", "native"]))
    );
    assert_eq!(cycle(&all, "et66"), Ok(made(&["dolch", "native", "et66"])));
    assert_eq!(cycle(&all, "dolch"), Ok(made(&["native", "et66", "dolch"])));
}

#[test]
fn a_look_change_picks_the_next_theme_then_the_owners() {
    let all = made(&["native", "et66", "dolch"]);
    assert_eq!(change(&all, "dolch"), Ok(made(&["native", "dolch"])));
    let e = change(&made(&["native"]), "native").expect_err("nothing to change to");
    assert!(e.contains("native"), "{e}");
}

#[test]
fn an_owners_theme_that_is_not_shipped_stops_the_route_before_any_pick() {
    let all = made(&["native", "et66"]);
    for route in [cycle(&all, "neon"), change(&all, "neon")] {
        let e = route.expect_err("no such card");
        assert!(e.contains("neon"), "{e}");
    }
}

#[test]
fn the_shipped_themes_give_one_card_each_ending_on_any_owners() {
    let ids = themes().expect("the tokens read");
    let shipped = Themes::shipped().expect("the tokens read");
    assert_eq!(ids.len(), shipped.list.len(), "one card per shipped theme");
    for owner in &ids {
        let route = cycle(&ids, owner).expect("a route");
        assert_eq!(route.len(), ids.len(), "{owner}");
        assert_eq!(route.last(), Some(owner));
        let mut sorted = route.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "each card once");
    }
}

#[test]
fn a_route_that_ends_elsewhere_stops_the_run_and_says_how_to_undo_it() {
    assert_eq!(back_to("native", "native"), Ok(()));
    let e = back_to("native", "et66").expect_err("the owner's theme moved");
    assert!(e.contains("native") && e.contains("et66"), "{e}");
    assert!(e.contains(THEME_LEFT), "{e}");
}

#[test]
fn only_a_pick_that_broke_off_owes_the_owners_card_again() {
    assert_eq!(
        undo(Broke::Pick, "native"),
        Some("native"),
        "any pick may have landed"
    );
    assert_eq!(undo(Broke::Cards, "native"), None, "no card was picked");
    assert_eq!(undo(Broke::Opened, "native"), None, "no card was picked");
}

/// The owner's theme in the fake runs, and the cycle from it.
const OWNER: &str = "native";

/// The cycle from `OWNER` through the fake's three themes.
fn cards() -> Vec<String> {
    cycle(&made(&["native", "et66", "dolch"]), OWNER).expect("a cycle")
}

#[test]
fn a_pick_failing_at_card_two_puts_the_owners_card_back_before_close() {
    let s = Fake::new().failing("pick dolch");
    let got = s.run(&cards());
    let steps = [
        "open",
        "section",
        "pick et66",
        "pick dolch",
        "restore native",
        "close",
        "hold",
    ];
    assert_eq!(s.steps(), steps);
    assert!(got.theme_back, "the owner's card went again");
    let e = got.error.expect("the pick broke");
    assert!(e.contains("picked 1 of 3") && e.contains(BACK), "{e}");
}

#[test]
fn a_failed_close_or_hold_after_a_whole_cycle_says_the_theme_is_back() {
    for step in ["close", "hold"] {
        let got = Fake::new().failing(step).run(&cards());
        assert!(got.theme_back, "{step}");
        let e = got.error.expect("a step failed");
        assert!(
            e.starts_with(step) && e.contains(BACK) && !e.contains(THEME_LEFT),
            "{e}"
        );
    }
}

#[test]
fn a_theme_left_elsewhere_is_said_and_marked_not_back() {
    let s = Fake::new().failing("pick dolch").failing("restore native");
    let got = s.run(&cards());
    assert!(!got.theme_back, "et66 stays");
    let e = got.error.expect("broke");
    assert!(e.contains("et66") && e.contains(THEME_LEFT), "{e}");
    let quiet = Fake::new().landing_nowhere("pick native").run(&cards());
    assert!(!quiet.theme_back);
    assert!(
        quiet.error.is_some_and(|e| e.contains(THEME_LEFT)),
        "a clean cycle that did not land"
    );
}

#[test]
fn settings_that_never_open_or_show_no_cards_pick_nothing_and_still_close_and_hold() {
    let s = Fake::new().failing("open");
    let got = s.run(&cards());
    assert_eq!(s.steps(), ["open", "close late", "hold"]);
    assert!(got.theme_back && got.error.is_some());
    let s = Fake::new().failing("section");
    let got = s.run(&cards());
    assert_eq!(s.steps(), ["open", "section", "close", "hold"]);
    assert!(got.theme_back && got.result().is_err());
}

#[test]
fn a_whole_route_runs_opened_once_before_its_first_pick_and_ends_clean() {
    let s = Fake::new();
    let mut seen = Vec::new();
    let got = route(
        &s,
        &cards(),
        OWNER,
        &mut || {
            seen.push(s.steps().len());
            Ok(())
        },
        &|| s.step("hold"),
    );
    assert_eq!(seen, [2], "after open and section");
    assert_eq!(
        got,
        Picked {
            error: None,
            theme_back: true
        }
    );
    assert_eq!(got.result(), Ok(()));
}

/// A Settings window that logs each step, fails the ones named, and keeps the theme its picks land on.
struct Fake {
    log: RefCell<Vec<String>>,
    fails: Vec<&'static str>,
    nowhere: Option<&'static str>,
    theme: RefCell<String>,
}

impl Fake {
    fn new() -> Self {
        Self {
            log: RefCell::default(),
            fails: Vec::new(),
            nowhere: None,
            theme: RefCell::new(OWNER.into()),
        }
    }

    /// The fake with `step` failing.
    fn failing(mut self, step: &'static str) -> Self {
        self.fails.push(step);
        self
    }

    /// The fake with `step` going without changing the theme.
    fn landing_nowhere(mut self, step: &'static str) -> Self {
        self.nowhere = Some(step);
        self
    }

    /// Logs `step`, an error when it is one that fails.
    fn step(&self, step: &str) -> Result<(), String> {
        self.log.borrow_mut().push(step.into());
        if self.fails.contains(&step) {
            return Err(step.into());
        }
        Ok(())
    }

    /// Logs picking `card` with `how`, and lands on it unless told not to.
    fn lands(&self, how: &str, card: &str) -> Result<(), String> {
        let step = format!("{how} {card}");
        self.step(&step)?;
        if self.nowhere != Some(step.as_str()) {
            card.clone_into(&mut self.theme.borrow_mut());
        }
        Ok(())
    }

    fn steps(&self) -> Vec<String> {
        self.log.borrow().clone()
    }

    /// The route through `cards`, with a hold that logs and fails as told.
    fn run(&self, cards: &[String]) -> Picked {
        route(self, cards, OWNER, &mut || Ok(()), &|| self.step("hold"))
    }
}

impl Look for Fake {
    type Win = ();

    fn open(&self) -> Result<(), String> {
        self.step("open")
    }

    fn close_late(&self) {
        let _ = self.step("close late");
    }

    fn section(&self, (): (), _: &str) -> Result<(), String> {
        self.step("section")
    }

    fn pick(&self, (): (), card: &str) -> Result<(), String> {
        self.lands("pick", card)
    }

    fn restore(&self, (): (), card: &str) -> Result<(), String> {
        self.lands("restore", card)
    }

    fn close(&self, (): ()) -> Result<(), String> {
        self.step("close")
    }

    fn theme(&self) -> Result<String, String> {
        Ok(self.theme.borrow().clone())
    }
}
