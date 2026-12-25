//! One run on the screen: the ground, then for each look and zoom a test build of its own and for each language its scenes. What
//! was the owner's before comes back also after a fault or a panic, and the test build's folder goes; a run that broke
//! off gives back all that it had.

use kx_module_api::ports::LayoutId;
use kx_platform::ui::SystemLook;
use kx_platform_windows::WinLook;
use kx_theme::Rgba;
use serde_json::{Value, json};

use super::clear::live::Ours;
use super::ground::window::Ground;
use super::harvest::Out;
use super::place::STOP;
use super::plan::{Job, Plan};
use super::pose::{Poser, Told};
use super::rig::{Here, Rig};
use super::stage::app::App;
use super::stage::{Hears, goes_on};
use super::table::{Look, Scene, Spot, Zoom};
use super::{COMMAND, measure, packs, rehearse, shown};
use crate::apps::Ctx;
use crate::copyend::{Ended, may_follow};
use crate::freshcopy::Fresh;
use crate::out::say;
use crate::{clipcopy, g8ui, keystate, win};

mod losses;
mod owner;
mod plain;
mod scene;

use losses::{Losses, Turn};
use owner::{Before, Real, Tongue};
use plain::plain;
use scene::Scenes;

/// What a run brought home, also when it broke off.
#[derive(Debug, Default)]
pub struct Taken {
    /// Why it broke off; none when it came to its end.
    pub error: Option<String>,
    /// What the pictures were taken on.
    pub facts: Value,
    /// The measured parts of the test build in each look and zoom.
    pub parts: Vec<Value>,
    /// A line for each of the book's pictures.
    pub pictures: Vec<Value>,
    /// A line for each time a scene was played: its film's numbers, and why it did not count when it did not.
    pub films: Vec<Value>,
    /// The moments for the uncut folder alone that were not caught, and the scenes that failed, and why.
    pub missed: Vec<Value>,
    /// How each test build went.
    pub copies: Vec<Value>,
}

/// The ground, and the layout the session types in through it.
type On<'a> = (&'a Ground, &'a Tongue<Real<'a>>);
/// What one test build is started for: the zoom with all it needs, and the look.
type Of<'a> = (&'a Rig<'a>, &'a Look, &'a Zoom);

/// What stays the same through a run.
struct Run<'a> {
    ctx: &'a Ctx<'a>,
    plan: &'a Plan<'a>,
    layouts: &'a [LayoutId],
    out: &'a Out,
    here: Here<'a>,
    losses: Losses,
}

/// Takes what `plan` says, each language on its layout in `layouts`, into `out`'s folders: all it has, also when it
/// broke off.
pub fn take(ctx: &Ctx, plan: &Plan, layouts: &[LayoutId], out: &Out) -> Taken {
    let mut taken = Taken::default();
    taken.error = drive(ctx, plan, layouts, out, &mut taken).err();
    taken
}

/// `take`, filling `taken` as it goes.
fn drive(
    ctx: &Ctx,
    plan: &Plan,
    layouts: &[LayoutId],
    out: &Out,
    taken: &mut Taken,
) -> Result<(), String> {
    let system = WinLook.read();
    plain(&system)?;
    let first = plan.looks.first().ok_or("no look to take")?;
    let run = Run {
        ctx,
        plan,
        layouts,
        out,
        here: Here::read(&ctx.cfg.dir, &ctx.cfg.shots, &system)?,
        losses: Losses::new(ctx.cfg.shots.time.lost),
    };
    let (set, screen) = (run.here.set(), run.here.screen);
    taken.facts = json!({
        "screen": [screen.all.w, screen.all.h], "dpi": screen.dpi, "hz": g8ui::refresh_hz(),
        "pointer_px": system.pointer_px,
    });
    rehearse::all(set, plan)?;
    packs::there(&clipcopy::program(ctx)?, plan)?;
    let ink = run.ink(first)?;
    let fresh = Fresh::open(ctx, COMMAND)?;
    let before = Before::note(Real(ctx));
    let ground = Ground::open(screen.all, (first.ground, ink), run.here.note.clone())?;
    let tongue = Tongue::note(Real(ctx), ground.hwnd())?;
    if keystate::caps_on(ground.hwnd())? {
        return Err("Caps Lock is on, which the pictures would show: turn it off".into());
    }
    let poser = Poser::new(fresh.data(), &ctx.cfg.shots.app.pose);
    let hears = (&fresh, &poser);
    let (got, last) = run.rounds(hears, (&ground, &tongue), taken);
    taken.missed.extend(run.losses.told());
    drop((tongue, ground, before));
    let closed = fresh.close(last.as_ref());
    match (got, closed) {
        (Err(why), Err(more)) => Err(format!("{why}; {more}")),
        (got, closed) => got.and(closed),
    }
}

impl Run<'_> {
    /// The colour of the desk's words in `look`.
    fn ink(&self, look: &Look) -> Result<Rgba, String> {
        let theme = self.here.themes.find(&look.theme).ok_or("no such theme")?;
        let ink = theme.palette(look.mode()?).get(&look.ink);
        ink.ok_or_else(|| "no such ink".into())
    }

    /// What is still to be played in `look` and `zoom` in language `n`.
    fn jobs(&self, (look, zoom): (&Look, &Zoom), n: usize) -> Vec<Job<'_>> {
        let mut jobs = self.plan.jobs_in(zoom, n);
        let lang = self.plan.langs.get(n).map_or("", |l| &l.name);
        jobs.retain(|j| self.losses.due([&look.name, lang, &j.scene.name]));
        jobs
    }

    /// Takes every look, then what is still to be made good, and gives how it went and how the last test build ended.
    fn rounds(
        &self,
        hears: Hears,
        on: On,
        taken: &mut Taken,
    ) -> (Result<(), String>, Option<Ended>) {
        loop {
            let (got, last) = self.looks(hears, on, taken);
            let over = may_follow(last.as_ref().map(|e| e.gone));
            if got.is_err() || !over || !self.losses.round() {
                return (got, last);
            }
            say!("the scenes that failed or were not played yet have their turn");
        }
    }

    /// Takes each look in each zoom that has scenes to play on a test build of its own, up to one that does not end: how
    /// the last one went comes back in any case, and its log goes into the uncut folder.
    fn looks(
        &self,
        hears: Hears,
        on: On,
        taken: &mut Taken,
    ) -> (Result<(), String>, Option<Ended>) {
        let mut last = None;
        for look in &self.plan.looks {
            for zoom in self.plan.zooms() {
                if (0..self.plan.langs.len()).all(|n| self.jobs((look, zoom), n).is_empty()) {
                    continue;
                }
                let rig = match Rig::new(self.here.set(), zoom) {
                    Ok(rig) => rig,
                    Err(why) => return (Err(why), last),
                };
                taken.facts["percent"][&zoom.name] = json!(rig.place.percent);
                let (got, ended) = self.start(hears, on, (&rig, look, zoom), taken);
                taken.copies.extend(ended.as_ref().map(Ended::line));
                let over = may_follow(ended.as_ref().map(|e| e.gone));
                last = ended;
                let name = format!("{}-{}{}", look.name, zoom.name, self.losses.name());
                let kept = self.out.keep.as_ref();
                let kept = kept.map_or(Ok(()), |k| k.log(&name, &hears.0.log()?));
                let got = got.and(kept);
                if got.is_err() || !over {
                    return (got, last);
                }
            }
        }
        (Ok(()), last)
    }

    /// Starts a test build in `of`'s look and zoom and takes every language's scenes on it; how it ended comes back in
    /// any case.
    fn start(
        &self,
        hears: Hears,
        on: On,
        of: Of,
        taken: &mut Taken,
    ) -> (Result<(), String>, Option<Ended>) {
        let ((rig, look, zoom), (fresh, poser)) = (of, hears);
        let table = rig.set.table;
        let (gate, app) = (&self.ctx.cfg.gate_input, &table.app);
        let args = || {
            fresh.write(&rig.place.settings(table, zoom, look))?;
            // What it knows from before it reads only as it starts.
            let first = Told::first(&table.known, zoom.version.as_ref(), rig.place.past());
            poser.tell(&first)?;
            let start = (&*gate.flag, zoom.dress(look).1);
            rig.place.args(table, start, &poser.file)
        };
        let args = match args() {
            Ok(args) => args,
            Err(e) => return (Err(e), None),
        };
        let (ready_ms, says) = (table.time.ready_ms, [&*gate.warn_line, &app.deaf_line]);
        fresh.with_args(&args, ready_ms, &says, |pid| {
            self.langs(pid, (on, hears), of, taken)
        })
    }

    /// Takes every language's scenes on the test build that runs as `pid`.
    fn langs(
        &self,
        pid: u32,
        (on, hears): (On, Hears),
        of: Of,
        taken: &mut Taken,
    ) -> Result<(), String> {
        let (rig, look, zoom) = of;
        let settings = rig.place.settings.clone();
        let aside = rig.set.table.aside.clone();
        let app = App::open(pid, rig.ring, (rig.place.app, settings), aside)?;
        let ours = Ours {
            ground: win::key(on.0.hwnd()),
            pids: vec![pid],
        };
        let scenes = Scenes::new((self, rig), (on, &app), look, (ours, hears))?;
        let layouts = self.layouts.iter().copied();
        let speaks: Vec<_> = self.plan.langs.iter().copied().zip(layouts).collect();
        if let (false, Some(first)) = (self.jobs((look, zoom), 0).is_empty(), speaks.first()) {
            scenes.speak(*first)?;
            taken.parts.extend(self.parts(&app, of)?);
        }
        let mut turns = Vec::new();
        for (n, speaks) in speaks.into_iter().enumerate() {
            turns.extend(self.jobs((look, zoom), n).into_iter().map(|job| Turn {
                of: [&look.name, &speaks.0.name, &job.scene.name],
                changes: job.scene.changes(),
                job: (job, speaks),
            }));
        }
        let play = |(job, speaks): &_| {
            let count = scenes.take(job, *speaks, taken)?;
            let (name, lang) = (&job.scene.name, &speaks.0.name);
            say!("{} {lang} {name}: {count} pictures", look.name);
            Ok(())
        };
        self.losses.each(&turns, || goes_on(on.0), play)
    }

    /// Measures the keyboard and each key that the zoom's scenes name, turn or click against its place by the board and
    /// the theme; those of the shortcuts layer, Stop and the row over the keys do not show yet.
    fn parts(&self, app: &App, (rig, look, zoom): Of) -> Result<Vec<Value>, String> {
        let theme = self.here.themes.find(zoom.dress(look).0);
        let theme = theme.ok_or("no such theme")?;
        let scenes = || {
            let jobs = self.plan.jobs.iter().map(|j| j.scene);
            jobs.filter(|s| s.zoom == zoom.name)
        };
        let clicked = scenes().flat_map(Scene::keys).map(|id| Spot::Id(id.into()));
        let spots = scenes().flat_map(Scene::app_spots).chain(clicked);
        let spots = spots.chain([Spot::Keyboard]);
        let extra = rig.place.extra();
        // What shows only later has no place yet to be held to.
        let views = shown::keys()?;
        let later = |id: &String| extra.layered(id) || id == STOP || views.contains(id);
        let layered = |s: &Spot| s.ids().iter().any(later);
        let mut parts = rig.place.parts(spots, f64::from(theme.look.gap_px));
        parts.retain(|spot, _| !layered(spot));
        let lines = parts.into_iter().map(|(spot, want)| {
            let mut line = measure::told(app.find(&spot), want, rig.off_by);
            line["part"] = json!(format!("{} {} {spot:?}", look.name, zoom.name));
            line
        });
        Ok(lines.collect())
    }
}
