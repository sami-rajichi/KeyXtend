//! A made-up screen for a scene that was played on the made-up stage: everything a picture may mark is drawn at the time
//! it comes, late or never when a test says so, and filmed as plain copies.

use kx_theme::Rgba;

use super::super::*;
use crate::shots::film::Copy;
use crate::shots::marks;
use crate::shots::paint::PIXEL;
use crate::shots::play::tests::{Fake, START, hold};
use crate::shots::play::{Stage, play};
use crate::shots::rig::Rig;
use crate::shots::table::Step;

/// Microseconds between two pictures of the made-up screen while something is pressed on it, and otherwise.
pub const FRAME: i64 = 20_000;
const SLOW: i64 = 10 * FRAME;
/// The grey of the first thing drawn, the step to the next one's, and the grey of the ring.
const GREY: u8 = 30;
const GREYS: usize = 12;
/// How many greys there are from the first one on; no step of `GREYS` meets one again before all were used.
const ROOM: usize = 215;
const RING: u8 = 10;
/// How much lighter a thing's own edge is, by which one that shrank in its place is told.
const EDGE: u8 = 5;
/// The page's ground between two parts of a picture.
const GROUND: Rgba = Rgba {
    r: 240,
    g: 230,
    b: 220,
    a: u8::MAX,
};
/// How long the app has drawn a part before a step looks for it, in µs.
const BEFORE: i64 = 300_000;

/// How the made-up screen shows a scene.
#[derive(Debug, Clone, Default)]
pub struct Shows {
    /// How long after the desk changed that is drawn, in µs.
    pub late_us: i64,
    /// What is never drawn.
    pub never: Option<Spot>,
    /// Pixels the ring is drawn too small on each side.
    pub less: i32,
    /// No copy came between these times after the press, in ms.
    pub hole: Option<(i64, i64)>,
    /// Nothing says where the badge is.
    pub mute: bool,
}

/// A scene played in one language, with the film of its box.
pub struct Set {
    pub scene: Scene,
    pub take: Take,
    pub area: Rect,
    pub stage: Fake,
    pub rig: &'static Rig<'static>,
    film: Film,
    lang: String,
    rtl: bool,
}

/// Fills `r`, a box of the screen, on `c`, whose corner lies at `from`, with the grey `v`.
fn fill(c: &mut Canvas, from: Rect, r: Rect, v: u8) {
    let all = area::rect(0, 0, c.w, c.h);
    let Some(r) = area::meet(area::within(r, from), all) else {
        return;
    };
    for y in r.y..r.y + r.h {
        let at = (area::len(y) * area::len(c.w) + area::len(r.x)) * PIXEL;
        c.bgra[at..at + area::len(r.w) * PIXEL].fill(v);
    }
}

/// Draws the edges of `r` as `fill` does its whole.
fn frame(c: &mut Canvas, from: Rect, r: Rect, v: u8) {
    let (right, low) = (r.x + r.w - 2, r.y + r.h - 2);
    for (x, y, w, h) in [
        (r.x, r.y, r.w, 2),
        (r.x, low, r.w, 2),
        (r.x, r.y, 2, r.h),
        (right, r.y, 2, r.h),
    ] {
        fill(c, from, area::rect(x, y, w, h), v);
    }
}

impl Set {
    /// The shipped scene that opens a menu, in `lang`, on a screen that `shows` it so.
    pub fn shown(lang: &str, shows: &Shows) -> Result<Self, Miss> {
        Self::of(hold(), lang, shows)
    }

    /// `scene` in `lang` on a screen that `shows` it so; a miss when its hold fired and no menu came.
    pub fn of(scene: Scene, lang: &str, shows: &Shows) -> Result<Self, Miss> {
        let (mut stage, rtl, rig) = Fake::of(&scene, lang);
        stage.mute = shows.mute;
        let thing = stage.find(scene.area.spot()).expect("found");
        let area = rig
            .area(&scene, thing, Reads::day(lang, rtl))
            .expect("a box");
        stage.dry.area = area;
        let take = play(&scene, &mut stage, rtl).expect("played");
        let mut set = Self {
            film: Film::new(area, 512),
            scene,
            take,
            area,
            stage,
            rig,
            lang: lang.into(),
            rtl,
        };
        set.film(shows);
        let (film, clocks) = (&set.film, &set.take.clocks);
        let least = rig.set.table.film.shown;
        let fired = marks::fired(film, &set.stage.dry.desks, clocks, least)?;
        set.take.clocks.fired_us = fired;
        Ok(set)
    }

    /// The time of the look that saw what the app draws at `at_us`: the next one soon after, else the last one before.
    fn seen(&self, at_us: i64) -> i64 {
        let soon = at_us..=at_us + BEFORE;
        let mut looks = self.take.looks.iter().map(|l| l.at_us);
        looks.find(|t| soon.contains(t)).unwrap_or(at_us)
    }

    /// Where each thing that a picture marks lies at `at_us` on a screen that draws the desk `late_us` later.
    fn lies(&self, spot: &Spot, at_us: i64, late_us: i64) -> Option<Rect> {
        if spot.of_app() {
            return self.take.app(spot, self.seen(at_us));
        }
        desk::at(&self.stage.dry.desks, at_us - late_us)?.whole_of(spot)
    }

    /// The app's windows at `at_us`.
    fn windows(&self, at_us: i64) -> Vec<Rect> {
        let look = self.take.look(self.seen(at_us));
        look.map_or_else(Vec::new, |l| l.windows.clone())
    }

    /// Everything that a program draws by itself of what the scene's pictures mark, and the menu, without what the screen
    /// never `shows`: a row is a part of the menu, and an end of what is marked up is a part of that.
    fn drawn(&self, shows: &Shows) -> Vec<Spot> {
        let marks = self.scene.shot.iter().flat_map(|s| s.marks.values());
        let mut spots: Vec<_> = marks.cloned().chain([Spot::Menu]).collect();
        spots.retain(|s| {
            let part = matches!(s, Spot::First | Spot::Last | Spot::Row(_));
            !part && shows.never.as_ref() != Some(s)
        });
        spots
    }

    /// Whether no copy came at `t` on a screen that `shows` the scene so.
    fn in_hole(&self, t: i64, shows: &Shows) -> bool {
        let pressed = self.take.clocks.pressed_us.unwrap_or(i64::MAX / 2);
        let after = |ms: i64| pressed + ms * 1_000;
        let hole = shows.hole;
        hole.is_some_and(|(from, to)| (after(from)..after(to)).contains(&t))
    }

    /// Draws the screen at `t` on the empty `c`: the app's windows, then each of `spots` where it lies, every one always
    /// in its own grey, so only what moves, grows, comes or goes changes a pixel.
    fn screen(&self, mut c: Canvas, t: i64, spots: &[Spot], shows: &Shows) -> Canvas {
        let windows = self.windows(t).into_iter().map(Some);
        let lies = spots.iter().map(|s| self.lies(s, t, shows.late_us));
        let grey = |n: usize| GREY + u8::try_from(n * GREYS % ROOM).expect("a grey");
        let all = (0..).map(grey).zip(windows.chain(lies));
        let mut all: Vec<_> = all.filter_map(|(v, r)| Some((v, r?))).collect();
        // The larger lies below, as a folder does under what looks out of it.
        all.sort_by_key(|(_, r)| -(r.w * r.h));
        for (v, r) in all {
            fill(&mut c, self.area, r, v);
            frame(&mut c, self.area, r, v + EDGE);
        }
        self.circles(&mut c, t, shows);
        c
    }

    /// Films the scene.
    fn film(&mut self, shows: &Shows) {
        let spots = self.drawn(shows);
        let step = if self.scene.steps.contains(&Step::Press) {
            FRAME
        } else {
            SLOW
        };
        let empty = Canvas::new(self.area.w, self.area.h, Rgba::WHITE);
        for n in 0..=(self.take.clocks.end_us - START) / step {
            let t = START + n * step;
            let mut c = self.screen(empty.clone(), t, &spots, shows);
            // One pixel changes in every picture, as something on a screen always does.
            let middle = area::rect(self.area.w / 2, self.area.h / 2, 1, 1);
            let v = u8::try_from(n % 200 + 20).expect("a grey");
            fill(&mut c, Rect::default(), middle, v);
            let mut ways = self.stage.dry.ways.iter().rev();
            let copy = Copy {
                at_us: t,
                bgra: c.bgra,
                // As plain copies, which cannot say what went by between them.
                lost: None,
                pointer: ways.find(|(at, _)| *at <= t).map(|(_, p)| *p),
            };
            if !self.in_hole(t, shows) {
                self.film.add(copy).expect("added");
            }
        }
    }

    /// Draws the ring and its burst as they are at `t`.
    fn circles(&self, c: &mut Canvas, t: i64, shows: &Shows) {
        let clocks = &self.take.clocks;
        let (Some(at), Some(pressed)) = (self.take.pressed_at, clocks.pressed_us) else {
            return;
        };
        let clicked = clocks.clicked_us.unwrap_or(i64::MAX);
        let drawn = |spot| shows.never.as_ref() != Some(&spot);
        if (pressed + 150_000..clicked).contains(&t) && drawn(Spot::Ring) {
            let whole = self.rig.ring.whole(at, self.rig.place.app);
            frame(c, self.area, area::grown(whole, -shows.less), RING);
        }
        let burst = ms(t, clicked.min(t)) / 420.0;
        if t >= clicked && burst <= 1.0 && drawn(Spot::Burst) {
            let burst = self.rig.ring.burst(at, self.rig.place.app, burst);
            fill(c, self.area, burst, RING);
        }
    }

    /// Runs `f` on the played scene, with small black pointers laid in.
    pub fn with<T>(&self, f: impl FnOnce(&Played) -> T) -> T {
        let desks = &self.stage.dry.desks;
        let own = self.rig.played(
            &self.film,
            &self.take,
            desks,
            (Reads::day(&self.lang, self.rtl), GROUND),
        );
        let pointers = super::pointers();
        f(&Played {
            pointers: &pointers,
            ..own
        })
    }

    /// Shot `name` of the scene.
    pub fn shot(&self, name: &str) -> &Shot {
        let shot = self.scene.shot.iter().find(|s| s.name == name);
        shot.expect("the shot")
    }

    /// The picture of shot `name`, or why there is none.
    pub fn make(&self, name: &str) -> Result<Made, Miss> {
        self.with(|p| p.make(self.shot(name)))
    }
}
