//! What must be so before a scene is filmed: nothing left open, every key off, its desk laid out, the test build told what
//! it hears, and nothing but our own windows in the box.

use std::cell::{Cell, RefCell};
use std::time::Instant;

use kx_mod_keyboard::Role;
use kx_module_api::ports::Rect;

use super::{Scenes, Speaks};
use crate::board;
use crate::out::say;
use crate::shots::clear::live;
use crate::shots::letters::ready::Ready;
use crate::shots::moment::Miss;
use crate::shots::place::STOP;
use crate::shots::plan::Job;
use crate::shots::play::{Stage, go};
use crate::shots::pose::Told;
use crate::shots::shown::{BUBBLE, CLOSE, SHUT};
use crate::shots::stage::Live;
use crate::shots::table::{Go, Spot, Turn};
use crate::win::ms_since;

/// The middle of a key.
const MIDDLE: [f64; 2] = [0.5, 0.5];

impl Scenes<'_> {
    /// Clicks on `by`, a part of the test build, until `open` no longer shows; nothing when it does not show.
    fn shut(&self, stage: &mut Live, open: &Spot, by: Spot) -> Result<(), String> {
        if self.app.find(open).is_none() {
            return Ok(());
        }
        let close = Go {
            to: by,
            at: MIDDLE,
            by: [0.0; 2],
            rtl: None,
        };
        go(&close, stage, false)?;
        stage.click()?;
        let gone = || self.app.find(open).is_none().then_some(());
        let max_ms = self.rig.set.table.time.until_max_ms;
        stage.wait(max_ms, &format!("{open:?} did not close"), gone)
    }

    /// Closes what a scene left open: Settings, and after one that broke off a panel over the keyboard, the banner's
    /// question, the words' menu, the bubble or the scroll pad's run.
    fn closed(&self, stage: &mut Live) -> Result<(), String> {
        let window = &self.rig.set.table.window;
        let settings = Spot::Window(window.title.clone());
        self.shut(stage, &settings, Spot::Part(window.close.clone()))?;
        for id in SHUT {
            let part = Spot::Part(id.into());
            self.shut(stage, &part, part.clone())?;
        }
        self.shut(stage, &Spot::Later, Spot::Later)?;
        CLOSE.into_iter().chain([BUBBLE, STOP]).try_for_each(|id| {
            let key = Spot::Id(id.into());
            self.shut(stage, &key, key.clone())
        })
    }

    /// Closes what a scene may have left open, brings the ground to the front in the scene's language, turns its keys
    /// off, moves the pointer away and lays out the scene's desk: whether that is mirrored.
    pub(super) fn ready(&self, stage: &mut Live, job: &Job, of: Speaks) -> Result<bool, String> {
        let (rig, lang) = (self.rig, of.0);
        self.closed(stage)?;
        self.speak(of)?;
        let zoom = rig.set.table.zoom_of(job.scene).ok_or("no such zoom")?;
        // While the shortcuts show, the keys under them do not, so those go first.
        let layer = board::id_of(Role::Layer)?;
        let mut turned: Vec<_> = rig.set.table.turned(zoom).into_iter().collect();
        turned.sort_by_key(|id| *id != layer);
        for id in turned {
            stage.turn(&Turn {
                id: id.into(),
                on: false,
                at: MIDDLE,
            })?;
        }
        stage.park()?;
        let book = rig.book(lang)?;
        let (desk, rtl) = rig.desk(job.scene, lang, &book)?;
        let ready = Ready::of(desk.texts(), &book)?;
        let on = (&desk, rig.place.heard());
        let told = Told::of(&job.scene.pose, lang, on, &rig.set.table.made)?;
        self.on.0.lay(desk, self.colours, ready)?;
        stage.told(told)?;
        Ok(rtl)
    }

    /// Waits until none of Windows' own layers lies on the ground, as such a one would take a click and goes by itself.
    pub(super) fn free(&self, stage: &Live) -> Result<(), String> {
        let told = Cell::new(false);
        let gone = || {
            let Some(layer) = live::layer(&self.ours) else {
                return Some(());
            };
            if !told.replace(true) {
                say!("the run waits until {layer} is gone");
            }
            None
        };
        let max_ms = self.rig.set.table.time.layer_max_ms;
        stage.wait(max_ms, "what Windows laid on the ground did not go", gone)
    }

    /// Waits until only our own windows have lain in `area` for the table's time; past its longest wait it fails with
    /// what lies there.
    pub(super) fn clear(&self, stage: &Live, area: Rect) -> Result<(), Miss> {
        let t = &self.rig.set.table.time;
        let (since, last) = (Cell::new(None::<Instant>), RefCell::new(None));
        let clear = || match live::check(&self.ours, area) {
            Ok(()) => {
                let from = since.get().unwrap_or_else(Instant::now);
                since.set(Some(from));
                last.replace(None);
                (ms_since(from) >= t.clear_ms).then_some(())
            }
            Err(miss) => {
                since.set(None);
                last.replace(Some(miss));
                None
            }
        };
        let waited = stage.wait(t.clear_max_ms, "the box did not stay clear", clear);
        waited.map_err(|e| last.take().unwrap_or_else(|| Miss::end(e)))
    }
}
