//! Picks the picture of a film that shows a moment: by the press the tool sent, the time the menu opened, and the app's
//! own times for the ring and its burst.

use std::collections::BTreeMap;

use super::film::Film;
use super::table::Moment;

/// Microseconds in a millisecond.
const US: f64 = 1000.0;

/// What a scene's steps did and when, in µs of Windows' own counter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Clocks {
    /// The press went out.
    pub pressed_us: Option<i64>,
    /// The hold fired: its right-click reached the desk.
    pub clicked_us: Option<i64>,
    /// The menu it opened was on the screen, as the film shows.
    pub fired_us: Option<i64>,
    /// Each `mark` step.
    pub marks: BTreeMap<String, i64>,
    /// The steps ended.
    pub end_us: i64,
}

/// The app's own times, in ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speeds {
    /// The ring starts this long after the press.
    pub ring_after: f64,
    /// The hold fires this long after the press.
    pub hold: f64,
    /// How long the burst lasts.
    pub burst: f64,
}

/// The picture of a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick {
    /// Which picture of the film.
    pub index: usize,
    /// The time asked for.
    pub wanted_us: i64,
    /// The time that picture came.
    pub shown_us: i64,
}

/// Why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Miss {
    /// The reason.
    pub why: String,
    /// The film has a hole there, so playing the scene again may help.
    pub again: bool,
}

impl Miss {
    /// A fault that another try will not help.
    pub fn end(why: impl Into<String>) -> Self {
        let why = why.into();
        Self { why, again: false }
    }

    /// A fault that another try may help.
    pub fn hole(why: impl Into<String>) -> Self {
        let why = why.into();
        Self { why, again: true }
    }
}

/// `share` of `ms`, in whole µs.
#[allow(
    clippy::cast_possible_truncation,
    reason = "A few seconds in µs fit, and `as` stops at the ends of the range."
)]
pub fn us(ms: f64, share: f64) -> i64 {
    (ms * share * US).round() as i64
}

/// When `m` is, by what happened (`c`) and the app's times (`s`).
pub fn when(m: &Moment, c: &Clocks, s: &Speeds) -> Result<i64, String> {
    let had = |at: Option<i64>, what: &str| at.ok_or_else(|| format!("{m:?}: {what}"));
    match m {
        Moment::End => Ok(c.end_us),
        Moment::Mark(name) => had(c.marks.get(name).copied(), "no such mark was reached"),
        Moment::Hold(share) => {
            let from = had(c.pressed_us, "nothing was pressed")?;
            Ok(from + us(s.ring_after, 1.0) + us(s.hold - s.ring_after, *share))
        }
        Moment::Burst(share) => Ok(had(c.fired_us, "the hold never fired")? + us(s.burst, *share)),
    }
}

/// The picture of `film` that shows `m`; for a movement no picture may have gone by unseen around it for longer than
/// `gap_ms`.
pub fn pick(film: &Film, m: &Moment, c: &Clocks, s: &Speeds, gap_ms: u64) -> Result<Pick, Miss> {
    let wanted_us = when(m, c, s).map_err(Miss::end)?;
    let none = || Miss::end("the film holds no picture");
    let index = film.showing(wanted_us).ok_or_else(none)?;
    let shown_us = film.at_us(index).ok_or_else(none)?;
    if m.moving() && !film.looks().sure(wanted_us, gap_ms) {
        return Err(Miss::hole(format!(
            "{m:?}: the screen gave no two pictures within {gap_ms} ms around it"
        )));
    }
    Ok(Pick {
        index,
        wanted_us,
        shown_us,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::film::Copy;
    use crate::shots::film::tests::{copy, film};

    const SPEEDS: Speeds = Speeds {
        ring_after: 150.0,
        hold: 1500.0,
        burst: 420.0,
    };

    /// A press at 1 s whose hold fired 1,504 ms later.
    fn clocks() -> Clocks {
        Clocks {
            pressed_us: Some(1_000_000),
            clicked_us: Some(2_500_000),
            fired_us: Some(2_504_000),
            marks: [("on-open".to_string(), 3_500_000)].into(),
            end_us: 4_000_000,
        }
    }

    /// A film by plain copies with a change every `step` µs from 1 s to 3 s.
    fn every(step: i64) -> Film {
        let count = 2_000_000 / step;
        let at = |n: i64| Copy {
            lost: None,
            ..copy(
                1_000_000 + n * step,
                u8::try_from(n % 250).unwrap() + 1,
                &[(0, 0)],
            )
        };
        film(&(0..=count).map(at).collect::<Vec<_>>())
    }

    #[test]
    fn half_of_the_ring_is_825_ms_after_the_press_and_a_third_of_the_burst_140_after_it_fired() {
        let at = |m| when(&m, &clocks(), &SPEEDS);
        assert_eq!(at(Moment::Hold(0.5)), Ok(1_825_000));
        assert_eq!(at(Moment::Hold(1.0)), Ok(2_500_000));
        assert_eq!(at(Moment::Burst(1.0 / 3.0)), Ok(2_644_000));
        assert_eq!(at(Moment::Mark("on-open".into())), Ok(3_500_000));
        assert_eq!(at(Moment::End), Ok(4_000_000));
    }

    #[test]
    fn a_moment_that_never_came_is_an_end_and_not_worth_another_try() {
        let none = Clocks::default();
        for m in [
            Moment::Hold(0.5),
            Moment::Burst(0.5),
            Moment::Mark("x".into()),
        ] {
            let miss = pick(&every(7000), &m, &none, &SPEEDS, 40).expect_err("never came");
            assert!(!miss.again, "{miss:?}");
        }
    }

    #[test]
    fn the_picture_is_the_one_shown_at_the_moment() {
        let got =
            pick(&every(7000), &Moment::Hold(0.5), &clocks(), &SPEEDS, 40).expect("a picture");
        assert_eq!((got.wanted_us, got.shown_us), (1_825_000, 1_819_000));
        assert_eq!(got.index, 117);
    }

    #[test]
    fn a_hole_at_a_movement_asks_for_another_try_and_a_rest_does_not_mind() {
        let f = every(100_000);
        let miss = pick(&f, &Moment::Hold(0.5), &clocks(), &SPEEDS, 40).expect_err("a hole");
        assert!(miss.again, "{miss:?}");
        let rest = pick(&f, &Moment::End, &clocks(), &SPEEDS, 40).expect("a rest");
        assert_eq!(rest.shown_us, 3_000_000);
    }
}
