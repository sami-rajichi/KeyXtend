//! Plays a scene's steps over a `Stage`: the real screen in a run, a made-up one in tests. It notes when each thing
//! happened and where the app's parts were, so every picture can be cut from the film afterwards.

use std::collections::BTreeMap;

use kx_module_api::ports::{Point, Rect};

use super::area;
use super::moment::Clocks;
use super::pointer::Shape;
use super::shown::View;
use super::table::{Go, Land, Say, Scene, Spot, Step, Turn, Until};

/// What a scene is played on.
pub trait Stage {
    /// Now, in µs of Windows' own counter.
    fn now_us(&self) -> i64;
    /// Fails once the run must end: the owner took the mouse or pressed Esc, or the filming stopped.
    fn check(&self) -> Result<(), String>;
    /// Where `spot` is now, a thing on the desk without its name; none when it does not show.
    fn find(&self, spot: &Spot) -> Result<Option<Rect>, String>;
    /// Where a part of the app that shows must lie by its own numbers, when nothing says where it is.
    fn guess(&self, spot: &Spot) -> Option<Rect>;
    /// Turns a key on or off with a click on it, unless it is so already.
    fn turn(&mut self, turn: &Turn) -> Result<(), String>;
    /// Moves the pointer to `to` as a hand does.
    fn go(&mut self, to: Point) -> Result<(), String>;
    /// Clicks where the pointer is.
    fn click(&mut self) -> Result<(), String>;
    /// Clicks there again, after a wait in which one sees what the last click did.
    fn again(&mut self) -> Result<(), String>;
    /// Presses the left button where the pointer is, and says when that went out.
    fn press(&mut self) -> Result<i64, String>;
    /// Lets the left button go.
    fn release(&mut self) -> Result<(), String>;
    /// Waits for something to happen.
    fn until(&mut self, what: &Until) -> Result<(), String>;
    /// Tells the app something, and waits until it took it.
    fn tell(&mut self, say: &Say) -> Result<(), String>;
    /// Waits until nothing in the box moves.
    fn still(&mut self) -> Result<(), String>;
    /// When the desk's menu last opened.
    fn opened_us(&self) -> Option<i64>;
    /// Every window of the app that shows, without those that go along with the pointer.
    fn windows(&self) -> Vec<Rect>;
    /// Where words of the app lie that the pointer must not cover, as far as the stage knows them: only the rehearsal does.
    fn words(&self) -> Vec<Rect> {
        Vec::new()
    }
    /// The measured view that the last step of its kind waited for.
    fn view(&self) -> Option<&'static View>;
    /// Which pointer shows; none while it is hidden.
    fn shape(&self) -> Option<Shape>;
    /// Pixels to a unit of the app.
    fn scale(&self) -> f64;
}

/// Where a part of the app was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// Its box.
    pub at: Rect,
    /// The app itself said so, so it counts as measured.
    pub read: bool,
}

/// What one look at the app found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    /// When it was.
    pub at_us: i64,
    /// Where each part was that the scene's pictures name.
    pub parts: BTreeMap<Spot, Seen>,
    /// The windows that showed.
    pub windows: Vec<Rect>,
    /// The words of the app that the stage knew.
    pub words: Vec<Rect>,
    /// The measured view that showed, as far as a step waited for one.
    pub view: Option<&'static View>,
    /// The pointer that showed.
    pub shape: Option<Shape>,
}

/// What a played scene leaves beside its film.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Take {
    /// When things happened.
    pub clocks: Clocks,
    /// Where the press was.
    pub pressed_at: Option<Point>,
    /// Where the kept film starts; the scene's start when no step says.
    pub from_us: Option<i64>,
    /// Each look at the app, the one as the scene began first.
    pub looks: Vec<Look>,
}

impl Take {
    /// The last look at the app by `at_us`, else the one as the scene began.
    pub fn look(&self, at_us: i64) -> Option<&Look> {
        let last = self.looks.iter().rev().find(|l| l.at_us <= at_us);
        last.or(self.looks.first())
    }

    /// Where the app's `spot` was at `at_us`; none when it did not show then.
    pub fn app(&self, spot: &Spot, at_us: i64) -> Option<Rect> {
        self.look(at_us)?.parts.get(spot).map(|s| s.at)
    }

    /// Where the app itself said its `spot` was at `at_us`.
    pub fn read(&self, spot: &Spot, at_us: i64) -> Option<Rect> {
        let seen = self.look(at_us)?.parts.get(spot);
        seen.filter(|s| s.read).map(|s| s.at)
    }

    /// When a look by `at_us` last found the app without what `there` tells; none when every one found it.
    pub fn without(&self, at_us: i64, there: impl Fn(&Look) -> bool) -> Option<i64> {
        let by_then = self.looks.iter().rev().filter(|l| l.at_us <= at_us);
        by_then
            .map(|l| (l.at_us, there(l)))
            .find(|(_, is)| !is)
            .map(|(t, _)| t)
    }
}

/// The point on the box `r` where a way ends as `land` says, at `scale` pixels to a unit.
pub fn target(r: Rect, land: Land, scale: f64) -> Point {
    let p = area::point(r, land.at);
    // The far edge of a box is no longer on it.
    let on = Point {
        x: p.x.min(r.x + r.w.max(1) - 1),
        y: p.y.min(r.y + r.h.max(1) - 1),
    };
    let [dx, dy] = land.by.map(|v| area::whole(v * scale));
    area::moved_point(on, dx, dy)
}

/// Plays `scene` on `stage`, whose filming runs already; `rtl` when its desk is mirrored.
pub fn play(scene: &Scene, stage: &mut dyn Stage, rtl: bool) -> Result<Take, String> {
    let mut take = Take::default();
    note(scene, stage, &mut take)?;
    for step in &scene.steps {
        stage.check()?;
        one(step, scene, stage, rtl, &mut take)
            .map_err(|e| format!("scene {}, step {step:?}: {e}", scene.name))?;
    }
    stage.check()?;
    note(scene, stage, &mut take)?;
    take.clocks.end_us = stage.now_us();
    let opened = stage.opened_us();
    take.clocks.clicked_us = opened.filter(|t| Some(*t) > take.clocks.pressed_us);
    Ok(take)
}

/// Does one step.
fn one(
    step: &Step,
    scene: &Scene,
    stage: &mut dyn Stage,
    rtl: bool,
    take: &mut Take,
) -> Result<(), String> {
    match step {
        Step::Key(turn) => stage.turn(turn),
        Step::Go(to) => go(to, stage, rtl).map(drop),
        Step::Click(to) => {
            go(to, stage, rtl)?;
            stage.click()
        }
        Step::Again(times) => (0..*times).try_for_each(|_| stage.again()),
        Step::Press => {
            take.pressed_at = stage
                .find(&Spot::Pointer)?
                .map(|r| area::point(r, [0.0; 2]));
            take.clocks.pressed_us = Some(stage.press()?);
            Ok(())
        }
        Step::Release => stage.release(),
        Step::Until(what) => stage.until(what),
        Step::Tell(say) => stage.tell(say),
        Step::Still => {
            stage.still()?;
            note(scene, stage, take)
        }
        Step::Mark(name) => {
            note(scene, stage, take)?;
            take.clocks.marks.insert(name.clone(), stage.now_us());
            Ok(())
        }
        Step::Film => {
            take.from_us = Some(stage.now_us());
            Ok(())
        }
    }
}

/// Moves the pointer to `to`; a part of the app may still be drawn anew, as Settings is after a change of language, so it
/// waits for that one. A way to such a part must end on it, as the click that follows would go to whatever lies beside it.
pub fn go(to: &Go, stage: &mut dyn Stage, rtl: bool) -> Result<Point, String> {
    if to.to.of_app() && stage.find(&to.to)?.is_none() {
        stage.until(&Until::Shows(to.to.clone()))?;
    }
    let of = stage.find(&to.to)?.ok_or("it does not show")?;
    let at = target(of, to.land(rtl), stage.scale());
    if to.to.of_app() && !area::over(of, at) {
        return Err(format!("the way ends at {at:?}, beside its thing {of:?}"));
    }
    stage.go(at)?;
    Ok(at)
}

/// Looks at the app: where the parts are that the scene's pictures name, its windows and the pointer. The badge counts
/// as gone while the pointer lies over a window of the app, which hides it there and still says where it would be.
fn note(scene: &Scene, stage: &dyn Stage, take: &mut Take) -> Result<(), String> {
    let mut parts = BTreeMap::new();
    let (windows, tip) = (stage.windows(), stage.find(&Spot::Pointer)?);
    let tip = tip.map(|r| area::point(r, [0.0; 2]));
    let hides = tip.is_some_and(|p| windows.iter().any(|w| area::over(*w, p)));
    for spot in scene.app_spots() {
        if hides && spot == Spot::Badge {
            continue;
        }
        let read = stage.find(&spot)?.map(|at| Seen { at, read: true });
        let guess = || stage.guess(&spot).map(|at| Seen { at, read: false });
        if let Some(there) = read.or_else(guess) {
            parts.insert(spot, there);
        }
    }
    take.looks.push(Look {
        at_us: stage.now_us(),
        parts,
        windows,
        words: stage.words(),
        view: stage.view(),
        shape: stage.shape(),
    });
    Ok(())
}

#[cfg(test)]
pub mod tests;
