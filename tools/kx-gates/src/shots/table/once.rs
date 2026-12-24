//! What a picture that serves every language may hold: nothing that brings a word along. What shows only while the
//! scene is played is for `compose`, and the words on keys are for the tests, as the board's own sizes say how far they
//! reach.

use super::{Moment, Placed, Scene, Shot, Spot, Step, Until};
use crate::shots::shown;

impl Scene {
    /// Refuses `shot`, which is taken in one language for all, when a word of that language may lie in it.
    pub(super) fn serves_all(&self, shot: &Shot) -> Result<(), String> {
        let named = |p: &&Placed| !p.bare || p.kind.worded();
        if let Some(p) = self.desk.iter().find(named) {
            return Err(format!(
                "its scene lays {:?} on the desk with its word",
                p.name
            ));
        }
        if self.opened(&shot.moment) {
            return Err("its scene has opened the menu by then, whose rows are words".into());
        }
        let mut spots = shot.marks.values().chain([shot.crop.spot()]);
        spots.try_for_each(|s| {
            let sign = matches!(s.bare(), Spot::Part(id) if shown::bare(id)?);
            if sign || !s.worded() {
                return Ok(());
            }
            Err(format!("{s:?} holds words"))
        })
    }

    /// The steps have waited for the menu by the moment `m`.
    fn opened(&self, m: &Moment) -> bool {
        let by_then = match m {
            Moment::Hold(_) => return false,
            Moment::Burst(_) => return true,
            Moment::End => self.steps.len(),
            Moment::Mark(_) => {
                let here = |s: &Step| matches!((s, m), (Step::Mark(a), Moment::Mark(b)) if a == b);
                let at = self.steps.iter().position(here);
                at.unwrap_or(self.steps.len())
            }
        };
        self.steps[..by_then].contains(&Step::Until(Until::Menu))
    }
}
