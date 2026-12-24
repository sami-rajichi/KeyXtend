//! What one scene must hold: it names only what is there, its steps can be done in their order, and its pictures come to
//! whole pixels.

use super::{SCALE_LEAST, is_whole, need, on, popped};
use crate::ftl;
use crate::shots::shown::{self, BUBBLE, CLOSE};
use crate::shots::table::{
    Aside, Crop, Go, Kind, Moment, Paged, Say, Scene, Shot, Side, Spot, Step, Until, Zoom,
};

/// The keys of the row over the keys whose click types nothing: its menu's button and Forget; those of `CLOSE` neither.
/// And the button that minimises the keyboard, with the bubble that brings it back.
const QUIET: [&str; 4] = ["words.menu", "words.menu-forget", "bar.minimise", BUBBLE];
/// Those that open a panel, which shows made-up things alone where the scene's pose gives it its lists.
const PANELS: [&str; 2] = ["clip", "fill"];
/// The view of a page of Settings that is a list, whose button at the right of the foot only opens a line to type in.
const LISTS: &str = "endings";

/// What a scene may name.
pub(super) struct Has {
    /// The keyboard's keys and buttons.
    pub keys: Vec<String>,
    /// Those of its keys whose click sends nothing to the program in front.
    pub quiet: Vec<String>,
    /// The one that rubs out, which does nothing over our own ground as nothing is typed there.
    pub erase: String,
    /// The names of the languages, and of each with each look, which may have a place of a cut of their own.
    pub reads: Vec<String>,
    /// The rows of the shortest menu.
    pub rows: usize,
    /// Where a mark may lie that is no thing itself.
    pub aside: Aside,
}

impl Has {
    /// Refuses a key the board lacks.
    fn key(&self, id: &str) -> Result<(), String> {
        let known = self.keys.iter().any(|k| k == id);
        need(known, || format!("the board has no key {id:?}"))
    }

    /// Refuses a click on the key `id` when it would act outside the test build: type, send, or open a program's window.
    fn quiet(&self, id: &str) -> Result<(), String> {
        self.key(id)?;
        need(self.quiet.iter().any(|k| k == id), || {
            format!("a click on the key {id} would act outside the test build")
        })
    }
}

impl Scene {
    /// Refuses a scene in `zoom` that takes nothing, names what is not there, or asks for a moment its steps never reach.
    pub(super) fn check(&self, zoom: &Zoom, has: &Has, fade: f64) -> Result<(), String> {
        let takes = !self.shot.is_empty() || !self.still.is_empty();
        need(takes, || "it takes no picture".into())?;
        need(self.known(), || {
            "its box must go by something that is there before its steps".into()
        })?;
        self.spots().try_for_each(|spot| {
            self.there(spot, zoom, has)
                .map_err(|e| format!("{spot:?}: {e}"))
        })?;
        self.within(has)?;
        self.mute(zoom)?;
        need(self.area.fits(&has.reads), || {
            format!("its box is empty or off its thing: {:?}", self.area)
        })?;
        self.presses()?;
        self.views()?;
        let once = self.shot.iter().filter(|s| s.once).count();
        need(once == 0 || once == self.shot.len(), || {
            "all its pictures are taken once or none, as its desk is mirrored for Arabic".into()
        })?;
        for shot in &self.shot {
            let crop = &shot.crop;
            need(crop.fits(&has.reads), || {
                format!(
                    "{}: its crop is empty or off its thing: {crop:?}",
                    shot.name
                )
            })?;
            self.picture(shot, (zoom.app, has.aside.out), fade)
                .map_err(|e| format!("{}: {e}", shot.name))?;
        }
        let stills = self.still.iter().map(|s| (&s.name, &s.moment));
        stills
            .into_iter()
            .try_for_each(|(name, m)| self.reaches(m).map_err(|e| format!("{name}: {e}")))
    }

    /// Refuses a click or a press that would act outside the test build.
    fn within(&self, has: &Has) -> Result<(), String> {
        self.steps.iter().try_for_each(|step| match step {
            Step::Key(turn) => has.quiet(&turn.id),
            _ => Ok(()),
        })?;
        // A click on a word over the keys types it, or forgets it; one on the keys of its menu types nothing.
        let safe = |id: &String| {
            let id = id.as_str();
            let opens = self.pose.lists.is_some() && PANELS.contains(&id);
            opens || id == has.erase || QUIET.contains(&id) || CLOSE.contains(&id)
        };
        need(self.adds(), || {
            "a click on the foot's right button would keep a change for good".into()
        })?;
        self.pressed().into_iter().try_for_each(|to| {
            let acts = matches!(to.bare(), Spot::Answers | Spot::Item(_));
            need(!acts, || {
                "a click on it would answer the question, or do what the menu's row says".into()
            })?;
            let mut ids = to.ids().iter().filter(|id| !safe(id));
            ids.try_for_each(|id| has.quiet(id))?;
            to.parts().iter().try_for_each(|id| popped::stays(id))
        })
    }

    /// The button at the right of Settings' foot is pressed only where it opens a line to type in.
    fn adds(&self) -> bool {
        let (mut on, mut shows) = (None, None);
        self.steps.iter().all(|step| {
            let presses = match step {
                Step::Until(Until::View(name)) => {
                    shows = Some(name.as_str());
                    false
                }
                Step::Go(go) | Step::Click(go) => {
                    on = Some(&go.to);
                    matches!(step, Step::Click(_))
                }
                _ => matches!(step, Step::Again(_) | Step::Press),
            };
            !presses || on != Some(&Spot::Foot(Side::Right)) || shows == Some(LISTS)
        })
    }

    /// A step has the first login of its lists typed.
    pub fn logs_in(&self) -> bool {
        self.steps.contains(&Step::Tell(Say::Login))
    }

    /// The names of the texts that it tells the test build or marks on its desk.
    pub fn told(&self) -> impl Iterator<Item = &String> {
        let typed = self.steps.iter().filter_map(|s| match s {
            Step::Tell(Say::Typed { word, .. }) => Some(word),
            _ => None,
        });
        let marked = self.desk.iter().filter_map(|p| p.marked.as_ref());
        self.pose.before.iter().chain(typed).chain(marked)
    }

    /// Refuses to wait for a view that nobody measured, or for the scroll pad's frame without a page on the desk, and a
    /// strip without a text.
    fn views(&self) -> Result<(), String> {
        let line = self.desk.iter().any(|p| p.kind.text());
        need(line || self.pose.strip.is_none(), || {
            "the strip finds no text".into()
        })?;
        let page = matches!(&self.pose.page, Some(Paged::Thing(_)));
        self.steps.iter().try_for_each(|step| match step {
            Step::Until(Until::View(name)) => {
                need(shown::known(name)?, || format!("no view {name:?}"))
            }
            Step::Until(Until::Framed) => need(page, || "the pad finds no page".into()),
            _ => Ok(()),
        })
    }

    /// Refuses a picture whose numbers make none, or that one language cannot take for all.
    fn picture(&self, shot: &Shot, (app, out): (f64, f64), fade: f64) -> Result<(), String> {
        need(shot.scale >= SCALE_LEAST, || {
            format!("its scale must be {SCALE_LEAST} or more")
        })?;
        need(shot.crop.sides(shot.scale), || {
            format!("at the scale {} its size is no whole pixels", shot.scale)
        })?;
        need(shot.soft.is_none_or(|v| v > fade), || {
            format!("its own edges must fade over more units than the page's {fade}")
        })?;
        let fade = shot.soft.unwrap_or(fade);
        need(shot.crop.reads(fade), || {
            format!("the page fades {fade} units of each edge, so nothing of it can be read")
        })?;
        need(shot.crop.parts(shot.scale / app, out), || {
            "its two parts do not come to its width, or leave nothing out".into()
        })?;
        let point = shot
            .all_marks()
            .find(|s| matches!(s, Spot::Pointer | Spot::Park));
        need(point.is_none(), || {
            "a mark must name what has a box, not a point".into()
        })?;
        let mut named = shot.cuts.iter().chain(shot.rtl.keys());
        let none = named.find(|name| !shot.marks.contains_key(*name));
        need(none.is_none(), || {
            format!("it cuts or turns {none:?}, which it does not mark")
        })?;
        if shot.once {
            self.serves_all(shot).map_err(|e| format!("once: {e}"))?;
        }
        self.reaches(&shot.moment)
    }

    /// Its box goes by something that is on the screen before its steps, or whose place is known: Settings.
    fn known(&self) -> bool {
        let known = [Spot::Keyboard, Spot::Park, Spot::Line];
        let spot = self.area.spot();
        known.contains(spot)
            || matches!(
                spot,
                Spot::Id(_) | Spot::All(_) | Spot::Thing(_) | Spot::Window(_)
            )
    }

    /// Every spot it names.
    pub fn spots(&self) -> impl Iterator<Item = &Spot> {
        let steps = self.steps.iter().filter_map(|s| match s {
            Step::Go(Go { to, .. }) | Step::Click(Go { to, .. }) => Some(to),
            Step::Until(Until::Shows(spot)) => Some(spot),
            _ => None,
        });
        let marks = self.shot.iter().flat_map(Shot::all_marks);
        let crops = self.shot.iter().map(|s| s.crop.spot());
        steps.chain(marks).chain(crops).chain([self.area.spot()])
    }

    /// Refuses a thing its desk lacks, and a key, a row, a window or a part of one that the product or the menu does not
    /// have or `zoom` does not open.
    fn there(&self, spot: &Spot, zoom: &Zoom, has: &Has) -> Result<(), String> {
        if let Spot::By(by) = spot {
            need(has.aside.lies.contains_key(&by.lies), || {
                format!("no place {:?} beside a thing", by.lies)
            })?;
        }
        let (rows, spot) = (has.rows, spot.bare());
        let line = || self.desk.iter().any(|p| p.kind.text());
        let lies = |kind| {
            need(self.desk.iter().any(|p| p.kind == kind), || {
                "it is not on the desk".into()
            })
        };
        popped::measured(spot)?;
        let opens = zoom.settings.is_some() || popped::pops(spot)?;
        need(!spot.of_panel() || opens, || {
            format!("zoom {} does not open Settings", zoom.name)
        })?;
        match spot {
            _ if !spot.parts().is_empty() => {
                spot.parts().iter().try_for_each(|id| popped::known(id))
            }
            Spot::Thing(name) | Spot::Shade(name) => {
                need(self.desk.iter().any(|p| p.name == *name), || {
                    "it is not on the desk".into()
                })
            }
            Spot::Row(n) => need(*n < rows, || format!("the menu has {rows} rows")),
            Spot::All(ids) | Spot::Either(ids) | Spot::Parts(ids) if ids.is_empty() => {
                Err("it names nothing".into())
            }
            Spot::Share(share) if !share.fits() => Err("it is no part of its key".into()),
            _ if spot.of_keys() => spot.ids().iter().try_for_each(|id| has.key(id)),
            Spot::Window(key) => ftl::every(key).map(drop),
            Spot::Caret => lies(Kind::Field),
            Spot::Heading => lies(Kind::Page),
            Spot::Tiles(0) => Err("it names nothing".into()),
            _ if spot.text() => need(line(), || "no line is on the desk".into()),
            _ => Ok(()),
        }
    }

    /// Refuses steps that press twice, let go of nothing, end with the button down or click off their thing.
    fn presses(&self) -> Result<(), String> {
        let ends = |g: &Go| on(g.at) && g.rtl.is_none_or(|own| on(own.at));
        let mut down = false;
        for step in &self.steps {
            let ok = match step {
                Step::Press => !std::mem::replace(&mut down, true),
                Step::Release => std::mem::replace(&mut down, false),
                Step::Key(t) => !down && on(t.at),
                Step::Click(g) => !down && ends(g),
                Step::Again(times) => !down && *times > 0,
                Step::Go(g) => ends(g),
                _ => true,
            };
            need(ok, || format!("the step {step:?} cannot be done there"))?;
        }
        need(!down, || "it ends with the button down".into())
    }

    /// Refuses a moment no step brings about, and a share outside 0 to 1.
    fn reaches(&self, m: &Moment) -> Result<(), String> {
        let pressed = self.steps.contains(&Step::Press);
        let ok = match m {
            Moment::End => true,
            Moment::Mark(name) => self.steps.contains(&Step::Mark(name.clone())),
            Moment::Hold(share) | Moment::Burst(share) => pressed && (0.0..=1.0).contains(share),
        };
        need(ok, || format!("the scene never comes to {m:?}"))
    }
}

impl Crop {
    /// Its numbers make a box, for each of `reads` that it names too.
    fn fits(&self, reads: &[String]) -> bool {
        match self {
            Self::Fit(f) => (0.0..1.0).contains(&f.rim) && f.wide != Some(0),
            Self::Page(p) => {
                let named = p.own.keys().all(|name| reads.contains(name));
                named && on(p.point) && p.owns().all(|a| on(a.point)) && !p.size.contains(&0)
            }
        }
    }

    /// Each split of it, `by` app units to a page unit, has two parts with `out` between them and leaves something out.
    fn parts(&self, by: f64, out: f64) -> bool {
        let Self::Page(p) = self else { return true };
        let mut all = p.split.into_iter().chain(p.owns().filter_map(|a| a.split));
        all.all(|s| {
            let long = f64::from(p.size[usize::from(s.down)]) * by;
            let fades = s.fade.is_none_or(|v| v > 0.0 && v < s.left / by);
            s.left > 0.0 && s.left + out < long && s.of > long && fades
        })
    }

    /// Its sides come to whole pixels at `scale`.
    fn sides(&self, scale: f64) -> bool {
        let is = |v: &u32| is_whole(f64::from(*v) * scale);
        match self {
            Self::Fit(f) => f.wide.iter().all(is),
            Self::Page(p) => p.size.iter().all(is),
        }
    }

    /// Something of it is left between edges that `fade` page units wide are no longer read.
    fn reads(&self, fade: f64) -> bool {
        let is = |v: &u32| f64::from(*v) > 2.0 * fade;
        match self {
            Self::Fit(f) => f.wide.iter().all(is),
            Self::Page(p) => p.size.iter().all(is),
        }
    }
}
