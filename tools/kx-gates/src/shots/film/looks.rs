//! Every look at the screen with its time, so a hole in the film is a time in which nobody looked, and never a movement
//! that stood still.

use serde_json::{Value, json};

use crate::shots::keep::{lost_told, ms};

/// Microseconds in a millisecond.
const US: i64 = 1000;

/// One look that brought a picture home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Look {
    at_us: i64,
    /// Pictures that went by unseen before it; none when nobody can say.
    lost: Option<u32>,
}

/// All of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Looks {
    all: Vec<Look>,
    /// Up to when the screen surely showed nothing new after the last one.
    rest_us: Option<i64>,
}

/// `gap_ms` in µs.
fn us(gap_ms: u64) -> i64 {
    i64::try_from(gap_ms).unwrap_or(i64::MAX).saturating_mul(US)
}

impl Looks {
    /// Adds a look at `at_us`, before which `lost` pictures went by, and gives its time, which is never before the last
    /// one's. What went by before the first is not lost.
    pub fn add(&mut self, at_us: i64, lost: Option<u32>) -> i64 {
        let at_us = self.all.last().map_or(at_us, |l| at_us.max(l.at_us));
        self.all.push(Look { at_us, lost });
        at_us
    }

    /// Notes that the screen showed nothing new up to `at_us`.
    pub fn rest(&mut self, at_us: i64) {
        self.rest_us = Some(at_us);
    }

    /// How many pictures of the screen went by unseen; none when nobody can say.
    pub fn lost(&self) -> Option<u32> {
        let after = self.all.iter().skip(1);
        after
            .map(|l| l.lost)
            .try_fold(0u32, |all, l| l.map(|n| all.saturating_add(n)))
    }

    /// How long nobody looked before look `n`, in µs: nothing when no picture went by unseen.
    fn before(&self, n: usize) -> i64 {
        match (self.all.get(n.wrapping_sub(1)), self.all.get(n)) {
            (Some(last), Some(now)) if now.lost != Some(0) => now.at_us - last.at_us,
            _ => 0,
        }
    }

    /// True when the picture at `at_us` is known within `gap_ms`: there was a look by then, and nothing unseen for
    /// longer around it.
    pub fn sure(&self, at_us: i64, gap_ms: u64) -> bool {
        let after = self.all.partition_point(|l| l.at_us <= at_us);
        let next = if after < self.all.len() {
            self.before(after) <= us(gap_ms)
        } else {
            self.rest_us.is_some_and(|t| t >= at_us)
        };
        after > 0 && next
    }

    /// The numbers for the report, in ms after the first look: how many looks, what was lost, the longest hole and all
    /// longer than `gap_ms`; the time of each look too when `whole`.
    pub fn told(&self, gap_ms: u64, whole: bool) -> Value {
        let from = self.all.first().map_or(0, |l| l.at_us);
        let holes = (1..self.all.len()).map(|n| (n, self.before(n)));
        let long = holes.clone().filter(|(_, long)| *long > us(gap_ms));
        let long: Vec<_> = long
            .map(|(n, long)| json!({ "at_ms": ms(self.all[n].at_us, from), "ms": ms(long, 0) }))
            .collect();
        let mut told = json!({
            "copies": self.all.len(), "lost": lost_told(self.lost()),
            "longest_ms": ms(holes.map(|(_, long)| long).max().unwrap_or(0), 0), "holes": long,
        });
        if whole {
            let at: Vec<f64> = self.all.iter().map(|l| ms(l.at_us, from)).collect();
            told["at_ms"] = json!(at);
        }
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks at `at` ms, before each of which `lost` pictures went by.
    fn looks(at: &[(i64, Option<u32>)]) -> Looks {
        let mut all = Looks::default();
        for (at_ms, lost) in at {
            all.add(at_ms * US, *lost);
        }
        all
    }

    #[test]
    fn a_movement_that_stood_still_is_no_hole_when_no_picture_went_by() {
        let l = looks(&[(0, Some(5)), (7, Some(0)), (207, Some(0)), (307, Some(3))]);
        assert!(
            l.sure(100 * US, 40),
            "the screen showed nothing new meanwhile"
        );
        assert!(!l.sure(250 * US, 40), "three pictures went by");
        assert!(l.sure(250 * US, 100), "within the gap");
        assert_eq!(
            l.lost(),
            Some(3),
            "what went by before the first is not lost"
        );
    }

    #[test]
    fn copies_that_cannot_tell_what_went_by_lie_close_together_or_leave_a_hole() {
        let l = looks(&[(0, None), (7, None), (14, None), (114, None)]);
        assert!(l.sure(10 * US, 40) && !l.sure(50 * US, 40));
        assert_eq!(l.lost(), None);
        assert_eq!(l.told(40, false)["lost"], json!("unknown"));
    }

    #[test]
    fn before_the_first_look_and_after_the_last_nobody_knows_unless_the_screen_rested() {
        let mut l = looks(&[(10, Some(0)), (17, Some(0))]);
        assert!(!l.sure(5 * US, 40) && !l.sure(30 * US, 40));
        l.rest(60 * US);
        assert!(l.sure(30 * US, 40) && !l.sure(61 * US, 40));
        assert!(!Looks::default().sure(0, 40));
    }

    #[test]
    fn the_report_names_each_hole_with_its_place_and_length_and_the_times_when_asked() {
        let l = looks(&[(10, None), (20, None), (120, None), (130, None)]);
        let told = l.told(40, true);
        assert_eq!(told["holes"], json!([{ "at_ms": 110.0, "ms": 100.0 }]));
        assert_eq!(
            (&told["copies"], &told["longest_ms"]),
            (&json!(4), &json!(100.0))
        );
        assert_eq!(told["at_ms"], json!([0.0, 10.0, 110.0, 120.0]));
        assert!(l.told(40, false).get("at_ms").is_none());
    }
}
