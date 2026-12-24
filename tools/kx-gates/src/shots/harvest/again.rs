//! Cuts a picture anew out of the uncut one of an earlier run, when only its place on the page changed: the rehearsal says
//! where everything lies, so nobody's screen is needed.

use super::stamp::stamp;
use super::{In, Out};
use crate::shots::compose::Played;
use crate::shots::keep::Of;
use crate::shots::plan::Job;
use crate::shots::pngs;
use crate::shots::table::{Scene, Shot};

impl Out {
    /// Puts each picture of `job`, as `played` in the rehearsal, on the shelf anew: why each that cannot be is refused.
    pub fn again(&self, played: &Played, job: &Job, of: In) -> Vec<String> {
        let shots = job.shots.iter();
        shots
            .filter_map(|shot| self.recut(played, (job.scene, shot), of).err())
            .collect()
    }

    /// The same for the picture of `shot` in `scene`.
    fn recut(&self, played: &Played, (scene, shot): (&Scene, &Shot), of: In) -> Result<(), String> {
        let keep = self.keep.as_ref().ok_or("no folder of uncut pictures")?;
        let framed = played.framed(shot).map_err(|miss| miss.why)?;
        let own = Of {
            name: &shot.name,
            lang: of.lang,
            look: of.look,
        };
        let uncut = keep.uncut(own, &stamp(played, scene, &shot.moment))?;
        let made = played.cut_from(&pngs::read(&uncut)?, shot, &framed);
        let made = made.map_err(|why| format!("{}: {why}", shot.name))?;
        self.shelve(shot, &made, of)
    }
}
