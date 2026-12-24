//! The scenes that failed or are still to be played. One scene's own fault costs that scene alone, in every language and
//! look, while several one after another mean that something else is wrong; each is tried once more when all others are done.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::out::say;

/// One playing of a scene: its look, its language and its name.
pub type Played<'a> = [&'a str; 3];

/// A scene to be played on the test build that runs.
pub struct Turn<'a, T> {
    /// Its look, its language and its name.
    pub of: Played<'a>,
    /// It changes a value in Settings and changes it back at its end.
    pub changes: bool,
    /// What it is played from.
    pub job: T,
}

/// In how many rounds a scene may fail before it counts as missed.
const ROUNDS: usize = 2;

/// A scene that is still to be made good, as `Played` names it: why, and how often it failed.
#[derive(Debug)]
struct Lost {
    of: [String; 3],
    why: String,
    failed: usize,
}

/// What failed, and the names of the scenes that did so one after another.
pub struct Losses {
    row: RefCell<BTreeSet<String>>,
    most: usize,
    lost: RefCell<Vec<Lost>>,
    round: Cell<usize>,
}

impl Losses {
    /// None yet, of which `most` different scenes in a row end the run.
    pub fn new(most: usize) -> Self {
        Self {
            row: RefCell::default(),
            most,
            lost: RefCell::default(),
            round: Cell::new(0),
        }
    }

    /// The scene `of` gave its pictures.
    pub fn none(&self, of: Played) {
        self.row.borrow_mut().clear();
        self.lost.borrow_mut().retain(|l| l.of != of);
    }

    /// One more, `of`, failed, `why` says how: whether the run, which `goes_on` or must end anyway, still does.
    pub fn more(&self, of: Played, why: &str, goes_on: &Result<(), String>) -> bool {
        let mut row = self.row.borrow_mut();
        row.insert(of[2].into());
        self.note(of, why, 1);
        goes_on.is_ok() && row.len() < self.most
    }

    /// Notes that `of` is still to be made good, `why`, and that it failed `failed` times more.
    fn note(&self, of: Played, why: &str, failed: usize) {
        let mut lost = self.lost.borrow_mut();
        let before = lost.iter().position(|l| l.of == of);
        let before = before.map_or(0, |at| lost.remove(at).failed);
        lost.push(Lost {
            of: of.map(str::to_string),
            why: why.into(),
            failed: before + failed,
        });
    }

    /// Plays `turns` one after another on the test build that runs, past those that fail; Err once the run must end. After
    /// one that failed and may have left a value in Settings changed, the rest waits for a new test build.
    pub fn each<T>(
        &self,
        turns: &[Turn<T>],
        goes_on: impl Fn() -> Result<(), String>,
        mut play: impl FnMut(&T) -> Result<(), String>,
    ) -> Result<(), String> {
        for (n, turn) in turns.iter().enumerate() {
            let Err(why) = play(&turn.job) else {
                self.none(turn.of);
                continue;
            };
            if !self.more(turn.of, &why, &goes_on()) {
                return Err(why);
            }
            say!("{why}: the run goes on without it");
            if turn.changes {
                let after = format!("not played yet, as before it {why}");
                let rest = turns.iter().skip(n + 1);
                rest.for_each(|t| self.note(t.of, &after, 0));
                return Ok(());
            }
        }
        Ok(())
    }

    /// True when the scene `of` is still to be played: all of them in the first round, then those that have a try left.
    pub fn due(&self, of: Played) -> bool {
        let lost = self.lost.borrow();
        self.round.get() == 0 || lost.iter().any(|l| l.of == of && l.failed < ROUNDS)
    }

    /// Begins the next round: whether there is anything to play in it.
    pub fn round(&self) -> bool {
        self.row.borrow_mut().clear();
        self.round.set(self.round.get() + 1);
        self.lost.borrow().iter().any(|l| l.failed < ROUNDS)
    }

    /// The round, for a name: nothing in the first.
    pub fn name(&self) -> String {
        match self.round.get() {
            0 => String::new(),
            round => format!("-again-{round}"),
        }
    }

    /// Those that failed and were not made good, as the result tells them.
    pub fn told(&self) -> Vec<Value> {
        let lost = self.lost.borrow();
        lost.iter().map(|l| json!({ "scene": l.why })).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RING: Played = ["day", "en", "ring"];
    const MENU: Played = ["day", "ar", "menu"];
    const CARRY: Played = ["day", "en", "carry"];

    #[test]
    fn so_many_in_a_row_end_the_run_and_a_scene_that_passes_starts_the_count_anew() {
        let losses = Losses::new(3);
        let more = |of| losses.more(of, "it failed", &Ok(()));
        assert!(more(RING) && more(MENU));
        losses.none(["day", "fr", "ring"]);
        assert_eq!([more(RING), more(MENU), more(CARRY)], [true, true, false]);
    }

    #[test]
    fn one_scene_never_ends_the_run_in_however_many_languages_and_looks_it_fails() {
        let losses = Losses::new(2);
        for look in ["day", "evening"] {
            for lang in ["en", "fr", "ar"] {
                assert!(losses.more([look, lang, "ring"], "it failed", &Ok(())));
            }
        }
        assert_eq!(losses.told().len(), 6, "each is told");
        assert!(!losses.more(MENU, "it failed", &Ok(())));
    }

    #[test]
    fn a_run_that_the_owner_ended_never_goes_on() {
        let end = Err("the owner's click".into());
        assert!(!Losses::new(3).more(RING, "it broke off", &end));
    }

    #[test]
    fn the_second_round_plays_only_what_failed_and_tells_what_fails_again() {
        let losses = Losses::new(3);
        assert!(losses.due(RING) && losses.due(MENU));
        for of in [RING, MENU] {
            losses.more(of, "the first time", &Ok(()));
        }
        losses.none(["day", "en", "menu"]);
        assert!(losses.round(), "two are to be played again");
        assert!(losses.due(RING) && losses.due(MENU) && !losses.due(["evening", "en", "ring"]));
        losses.none(RING);
        losses.more(MENU, "the second time", &Ok(()));
        assert_eq!(losses.told(), [json!({ "scene": "the second time" })]);
    }

    /// Plays three scenes, of which the first sets a value to 8 and back to 15 and breaks off in between in its first
    /// `breaks` tries, on a new test build each round, all of which begin at 15: what each scene that passed showed, and
    /// what was missed.
    fn filmed(mut breaks: usize) -> (Vec<(&'static str, u32)>, Vec<Value>) {
        const LANGS: [&str; 3] = ["en", "fr", "ar"];
        let (losses, mut shown) = (Losses::new(3), Vec::new());
        loop {
            let of = |lang| ["day", lang, "rows"];
            let due = LANGS.into_iter().filter(|lang| losses.due(of(lang)));
            let turns = due.map(|job| Turn {
                of: of(job),
                changes: true,
                job,
            });
            let mut value = 15;
            let play = |lang: &&'static str| {
                if *lang == "en" && breaks > 0 {
                    breaks -= 1;
                    value = 8;
                    return Err("it broke off".into());
                }
                shown.push((*lang, value));
                Ok(())
            };
            let played = losses.each(&turns.collect::<Vec<_>>(), || Ok(()), play);
            assert_eq!(played, Ok(()));
            if !losses.round() {
                return (shown, losses.told());
            }
        }
    }

    #[test]
    fn no_scene_is_filmed_on_a_test_build_where_one_may_have_left_a_value_changed() {
        let (shown, missed) = filmed(1);
        assert_eq!(shown, [("en", 15), ("fr", 15), ("ar", 15)]);
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn a_scene_that_breaks_off_again_keeps_no_other_from_its_turn() {
        let (shown, missed) = filmed(2);
        assert_eq!(shown, [("fr", 15), ("ar", 15)]);
        assert_eq!(missed, [json!({ "scene": "it broke off" })]);
    }

    #[test]
    fn no_second_round_begins_when_nothing_failed() {
        let losses = Losses::new(3);
        losses.none(RING);
        assert_eq!((&*losses.name(), losses.round()), ("", false));
        assert!(!losses.name().is_empty() && losses.told().is_empty());
    }
}
