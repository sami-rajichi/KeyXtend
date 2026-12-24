//! One scene on the screen: every key off, the pointer away, the desk laid out, only our windows in the box; then it is
//! filmed and played, and again when its film has a hole.

use std::sync::Arc;

use kx_module_api::ports::LayoutId;
use serde_json::{Value, json};

use super::{On, Run, Taken};
use crate::out::{self, say};
use crate::shots::clear::live::{self, Ours};
use crate::shots::eye;
use crate::shots::film::Film;
use crate::shots::film::roll::{Shared, roll};
use crate::shots::harvest::{In, Stored};
use crate::shots::marks;
use crate::shots::moment::Miss;
use crate::shots::paint::Colours;
use crate::shots::plan::Job;
use crate::shots::play::{Stage, Take, play};
use crate::shots::rig::Rig;
use crate::shots::stage::app::App;
use crate::shots::stage::asked::Asked;
use crate::shots::stage::{Hears, Live, Worn, goes_on};
use crate::shots::table::{Lang, Look, Reads, Scene};
use crate::win;

mod ready;

/// A language and the layout it is typed in.
type Speaks<'a> = (&'a Lang, LayoutId);

/// A scene's film, what its steps left or why one failed, and whether its desk is mirrored.
type Filmed = (Film, Result<Take, Miss>, bool);

/// Why a filming that broke off gives nothing: without another try when the steps of `scene` broke off with it and may
/// have left a value in Settings changed, as that try would begin from there.
fn broken(scene: &Scene, broke: bool, miss: Miss) -> Miss {
    if !miss.again || !broke || !scene.changes() {
        return miss;
    }
    Miss::end(format!(
        "{}; it may have changed a value in Settings, so it is not played again on this test build",
        miss.why
    ))
}

/// What the line of a scene that failed says of its film, which `keep` writes; nothing once `run` says that the owner
/// ended it, who gets the screen back at once then.
fn kept(run: &Result<(), String>, keep: impl FnOnce() -> Result<Option<String>, String>) -> Value {
    if run.is_err() {
        return Value::Null;
    }
    keep().map_or_else(|why| json!(why), |file| json!(file))
}

/// The scenes of one test build.
pub struct Scenes<'a> {
    run: &'a Run<'a>,
    rig: &'a Rig<'a>,
    on: On<'a>,
    app: &'a App,
    look: &'a Look,
    colours: Colours,
    ours: Ours,
    hears: Hears<'a>,
}

/// Asks the filming to end when dropped, so a panic in a step never waits for it forever.
struct Stop<'a>(&'a Shared);

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.stop();
    }
}

impl<'a> Scenes<'a> {
    /// The scenes of `run` in the zoom of `rig` on the ground of `on` and `app` in `look`, whose windows are `ours` and
    /// which `hears` what it is told.
    pub fn new(
        (run, rig): (&'a Run<'a>, &'a Rig<'a>),
        (on, app): (On<'a>, &'a App),
        look: &'a Look,
        (ours, hears): (Ours, Hears<'a>),
    ) -> Result<Self, String> {
        Ok(Self {
            run,
            rig,
            on,
            app,
            look,
            colours: Colours {
                ground: look.ground,
                ink: run.ink(look)?,
                sheet: look.sheet,
                folder: look.folder,
            },
            ours,
            hears,
        })
    }

    /// Has the session type in the layout of `lang` and waits until the keyboard names itself in that language.
    pub fn speak(&self, (lang, layout): Speaks) -> Result<(), String> {
        self.on.1.speak(layout)?;
        self.answers(lang)
    }

    /// Waits until the keyboard names itself in `lang`.
    fn answers(&self, lang: &Lang) -> Result<(), String> {
        let ctx = self.run.ctx;
        let (max_ms, poll_ms) = (self.rig.set.table.time.lang_max_ms, ctx.cfg.timing.poll_ms);
        let asked = Asked::default();
        let speaks = || asked.yes(self.app.speaks(&lang.name));
        win::poll_until(max_ms, poll_ms, speaks).ok_or_else(|| {
            let name = &lang.name;
            asked.missed(&format!(
                "the keyboard does not speak {name} within {max_ms} ms"
            ))
        })
    }

    /// Takes `job` in `lang` into `taken`, again when its film has a hole: how many of the book's pictures it gave. Every
    /// try leaves a line there with its film's numbers.
    pub fn take(&self, job: &Job, of: Speaks, taken: &mut Taken) -> Result<usize, String> {
        let (lang, tries) = (of.0, self.rig.set.table.time.tries);
        let (name, look) = (&job.scene.name, &self.look.name);
        let mut last = String::new();
        for n in 1..=tries {
            let mut film = json!({ "scene": name, "lang": lang.name, "look": look, "try": n });
            let got = self.once(job, of, &mut film);
            match &got {
                Ok(stored) if stored.left.is_empty() => {}
                Ok(stored) => film["left"] = json!(stored.left),
                Err(miss) => film["why"] = json!(miss.why),
            }
            taken.films.push(film);
            let miss = match got {
                Ok(stored) => {
                    let count = stored.lines.len();
                    taken.pictures.extend(stored.lines);
                    taken.missed.extend(stored.missed);
                    return Ok(count);
                }
                Err(miss) => miss,
            };
            last = format!("{name} {} {look}: {}", lang.name, miss.why);
            if !miss.again || goes_on(self.on.0).is_err() {
                break;
            }
            say!("{last} (try {n} of {tries})");
        }
        Err(last)
    }

    /// Plays `job`'s scene once in `of`'s language and stores what it takes; its film's numbers go into `line`. When it
    /// fails, its whole film goes into the uncut folder instead, unless the owner ended the run.
    fn once(&self, job: &Job, of: Speaks, line: &mut Value) -> Result<Stored, Miss> {
        let (film, played, rtl) = self.filmed(job, of, line)?;
        let mut take = Take::default();
        let desks = self.on.0.log();
        let from = In {
            lang: &of.0.name,
            look: &self.look.name,
        };
        let store = || {
            take = played?;
            // Settings took the front meanwhile, and no other window may have changed the language.
            self.answers(of.0).map_err(Miss::end)?;
            let shown = self.rig.set.table.film.shown;
            take.clocks.fired_us = marks::fired(&film, &desks, &take.clocks, shown)?;
            let played = self.rig.played(
                &film,
                &take,
                &desks,
                (self.reads(of, rtl), self.look.ground),
            );
            self.run.out.store(&played, job, from)
        };
        let got = store();
        if let Err(miss) = &got {
            let played = self.rig.played(
                &film,
                &take,
                &desks,
                (self.reads(of, rtl), self.look.ground),
            );
            let (out, name) = (&self.run.out, &job.scene.name);
            let keep = || out.failed(&played, name, &miss.why, from);
            line["kept"] = kept(&goes_on(self.on.0), keep);
        }
        got
    }

    /// Whose words the pictures hold, on a desk that is mirrored when `rtl`.
    fn reads(&self, of: Speaks<'a>, rtl: bool) -> Reads<'a> {
        Reads {
            lang: &of.0.name,
            look: &self.look.name,
            rtl,
        }
    }

    /// Readies the screen for `job`'s scene, then plays it while it is filmed: the film, what the steps left or why one
    /// failed, and whether its desk is mirrored. The film's numbers go into `line` in any case, with the time of each copy
    /// when it does not count. A filming that broke off gives no film, as another window may have come into its box.
    fn filmed(&self, job: &Job, of: Speaks, line: &mut Value) -> Result<Filmed, Miss> {
        let (scene, table) = (job.scene, self.rig.set.table);
        let room = self.rig.place.room;
        let zoom = table
            .zoom_of(scene)
            .ok_or_else(|| Miss::end("no such zoom"))?;
        let worn = Worn {
            lang: &of.0.name,
            dress: zoom.dress(self.look),
        };
        let on = (self.on.0, self.app);
        let mut stage = Live::new((self.run.ctx, table), on, (room, self.hears), worn);
        self.free(&stage).map_err(Miss::end)?;
        let rtl = self.ready(&mut stage, job, of).map_err(Miss::end)?;
        let thing = stage.find(scene.area.spot()).map_err(Miss::end)?;
        let area = self
            .rig
            .area(scene, thing, self.reads(of, rtl))
            .map_err(Miss::end)?;
        stage.snaps = scene.snap.map(|snap| (area, snap));
        self.clear(&stage, area)?;
        let shared = Arc::new(Shared::new(Film::new(area, table.film.max_mb)));
        let (ours, copy_ms) = (self.ours.clone(), table.time.copy_ms);
        let clear = || live::check(&ours, area);
        let take = std::thread::scope(|s| {
            let _stop = Stop(&shared);
            s.spawn(|| roll(&mut *eye::open(area), &clear, &shared, copy_ms));
            stage.film = Some(Arc::clone(&shared));
            self.first(&stage, &shared)?;
            play(scene, &mut stage, rtl)
        });
        drop(stage);
        // Why the filming stopped by itself says more than the step it broke off, and whether another try may help.
        let film = shared.take();
        let whole = film.is_err() || take.is_err();
        out::join(line, shared.told(table.time.gap_ms, whole));
        let film = film.map_err(|miss| broken(scene, take.is_err(), miss))?;
        Ok((film, take.map_err(Miss::end), rtl))
    }

    /// Waits for the first picture; the ground draws itself again meanwhile, as a screen at rest hands none over.
    fn first(&self, stage: &Live, shared: &Shared) -> Result<(), String> {
        let began = || {
            let began = shared.began();
            if !began {
                self.on.0.renew();
            }
            began.then_some(())
        };
        let max_ms = self.rig.set.table.time.settle_max_ms;
        stage.wait(max_ms, "the screen handed over no picture", began)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::play::tests::scene;

    #[test]
    fn a_failed_scenes_film_is_kept_only_while_the_run_goes_on() {
        let none = || -> Result<Option<String>, String> { panic!("the screen comes back first") };
        assert_eq!(kept(&Err("the owner's click".into()), none), Value::Null);
        let file = || Ok(Some("films/menu-failed-en-day.png".to_string()));
        assert_eq!(kept(&Ok(()), file), json!("films/menu-failed-en-day.png"));
        assert_eq!(kept(&Ok(()), || Err("full".into())), json!("full"));
    }

    #[test]
    fn a_scene_that_broke_off_among_its_clicks_on_a_value_is_not_played_again() {
        let lost = || Miss::hole("the screen is no longer handed over");
        let again = |name: &str, broke| broken(&scene(name), broke, lost());
        let miss = again("settings-rows", true);
        assert!(!miss.again, "{miss:?}");
        assert!(miss.why.starts_with(&lost().why) && miss.why.contains("changed a value"));
        assert_eq!(again("settings-rows", false), lost(), "its steps were done");
        assert_eq!(again("settings", true), lost(), "it changes nothing");
    }
}
