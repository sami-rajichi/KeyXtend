//! What the running test build is told: it goes into the file of poses, and the stage goes on once the test build's log says
//! that it took it.

use super::Live;
use crate::freshcopy::Fresh;
use crate::shots::pose::{Poser, Told, Under, With, taken};
use crate::shots::table::{Say, Spot};

/// The test build's folder, whose log says what it took, and the poses it is told.
pub type Hears<'a> = (&'a Fresh<'a>, &'a Poser);

impl Live<'_> {
    /// Tells the test build `told`, and waits until it took it.
    pub fn told(&mut self, told: Told) -> Result<(), String> {
        let (fresh, poser) = self.hears;
        let number = poser.tell(&told)?;
        let took = || {
            let log = fresh.log().ok()?;
            taken(&log, &self.table.app.posed_line, number).then_some(())
        };
        let why = "the test build did not hear what it was told";
        self.wait(self.table.time.until_max_ms, why, took)?;
        self.told = told;
        Ok(())
    }

    /// What lies under Snip's windows, in a scene that shows them.
    fn under(&self) -> Option<Under> {
        let (area, snap) = self.snaps.as_ref()?;
        let marked = self.ground.desk(|d| d.whole_of(&Spot::Chosen)).flatten();
        Some(snap.under(*area, self.app.scale, marked))
    }

    /// Tells it `say` over what it was told last; before a page of Snip the ground's own picture goes beside the poses.
    pub(super) fn then(&mut self, say: &Say) -> Result<(), String> {
        let mut langs = self.table.lang.iter();
        let lang = langs.find(|l| l.name == self.worn.lang);
        let with = With {
            lang: lang.ok_or("no such language")?,
            room: self.room,
            said: &self.table.said,
            under: self.under(),
        };
        if let (Say::Snip(_), Some(under)) = (say, &with.under) {
            let picture = self.ground.picture(under.screen);
            let picture = picture.ok_or("the scene's box reaches past the ground")?;
            self.hears.1.lay(&picture)?;
        }
        let next = self.told.then(say, &with)?;
        self.told(next)
    }
}
