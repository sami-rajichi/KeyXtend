//! What a run plays and how long it needs, worked out from the table before anything is started.

use serde_json::{Value, json};

use super::ask::Ask;
use super::table::{Lang, Look, Scene, Shot, Shots, Step, Still, Zoom};
use crate::fit::{times, total};

/// Milliseconds in a second and in a minute.
const S: u64 = 1000;
const MINUTE: u64 = 60 * S;

/// How long the simulated hand and the app take, in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// One way of the pointer.
    pub go: u64,
    /// One click.
    pub click: u64,
    /// The app's hold.
    pub hold: u64,
}

/// One scene to play and what to take from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Job<'a> {
    /// The scene.
    pub scene: &'a Scene,
    /// The book's pictures.
    pub shots: Vec<&'a Shot>,
    /// The moments for the uncut folder.
    pub stills: Vec<&'a Still>,
}

impl Job<'_> {
    /// The names of what is taken.
    fn names(&self) -> Vec<&str> {
        let stills = self.stills.iter().map(|s| s.name.as_str());
        self.shots
            .iter()
            .map(|s| s.name.as_str())
            .chain(stills)
            .collect()
    }
}

/// A run: every look in every zoom with every language, and in each every job; a scene that serves every language only in
/// the first one.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan<'a> {
    /// The table.
    table: &'a Shots,
    /// The looks.
    pub looks: Vec<&'a Look>,
    /// The languages.
    pub langs: Vec<&'a Lang>,
    /// The scenes.
    pub jobs: Vec<Job<'a>>,
    /// About how long it takes, in ms.
    pub ms: u64,
}

/// Those of `all` that `asked` names, or all of them; an error for a name there is not.
fn chosen<'a, T>(
    what: &str,
    all: &'a [T],
    asked: &[String],
    name: impl Fn(&T) -> &str,
) -> Result<Vec<&'a T>, String> {
    let known: Vec<&str> = all.iter().map(&name).collect();
    if let Some(bad) = asked.iter().find(|a| !known.contains(&a.as_str())) {
        return Err(format!("no {what} {bad:?}: there are {}", known.join(", ")));
    }
    let takes = |t: &&T| asked.is_empty() || asked.iter().any(|a| a == name(t));
    Ok(all.iter().filter(takes).collect())
}

/// What to take from `scene` as `ask` says; none when nothing of it is asked for.
fn job<'a>(scene: &'a Scene, ask: &Ask) -> Option<Job<'a>> {
    let named = |name: &str| ask.only.iter().any(|a| a == name);
    let all = ask.only.is_empty() || named(&scene.name);
    let shots: Vec<_> = scene
        .shot
        .iter()
        .filter(|s| all || named(&s.name))
        .collect();
    // A scene that is played anyway gives its other moments for nothing, once there is a folder for them.
    let more = |s: &&Still| ask.keep.is_some() && (all || !shots.is_empty() || named(&s.name));
    let stills: Vec<_> = scene.still.iter().filter(more).collect();
    (!shots.is_empty() || !stills.is_empty()).then_some(Job {
        scene,
        shots,
        stills,
    })
}

impl<'a> Plan<'a> {
    /// The run that `ask` asks for out of `table`, at the hand's `pace`.
    pub fn new(table: &'a Shots, ask: &Ask, pace: Pace) -> Result<Self, String> {
        let looks = chosen("look", &table.look, &ask.looks, |l| &l.name)?;
        let langs = chosen("language", &table.lang, &ask.langs, |l| &l.name)?;
        let stills = table.scene.iter().flat_map(|s| &s.still);
        let scenes = table.scene.iter().map(|s| s.name.as_str());
        let stills: Vec<&str> = stills.map(|s| s.name.as_str()).chain(scenes).collect();
        let known = |a: &&String| table.names().chain(stills.iter().copied()).any(|n| n == *a);
        if let Some(bad) = ask.only.iter().find(|a| !known(a)) {
            let shots: Vec<_> = table.names().collect();
            return Err(format!("no shot {bad:?}: there are {}", shots.join(", ")));
        }
        let jobs: Vec<_> = table.scene.iter().filter_map(|s| job(s, ask)).collect();
        if jobs.is_empty() {
            return Err(
                "the moments asked for go only into the uncut folder: name one with --keep".into(),
            );
        }
        let mut plan = Self {
            table,
            looks,
            langs,
            jobs,
            ms: 0,
        };
        let lang = |zoom: &Zoom, n: usize| {
            let jobs = plan.jobs_in(zoom, n).into_iter();
            let scenes: Vec<u64> = jobs.map(|j| scene_ms(j.scene, table, pace)).collect();
            if scenes.is_empty() {
                return 0;
            }
            total(&[table.time.lang_s * S, total(&scenes)])
        };
        let zooms = plan.zooms().map(|zoom| {
            let langs: Vec<u64> = (0..plan.langs.len()).map(|n| lang(zoom, n)).collect();
            total(&[table.time.start_s * S, total(&langs)])
        });
        let look = total(&zooms.collect::<Vec<_>>());
        plan.ms = times(plan.looks.len(), look);
        Ok(plan)
    }

    /// The minutes it takes, whole and rounded up.
    pub fn minutes(&self) -> u64 {
        self.ms.div_ceil(MINUTE)
    }

    /// The zooms that its scenes are played in, in the table's order: each has a start of the test build.
    pub fn zooms(&self) -> impl Iterator<Item = &'a Zoom> {
        let used = |z: &&Zoom| self.jobs.iter().any(|j| j.scene.zoom == z.name);
        self.table.zoom.iter().filter(used)
    }

    /// What is played in `zoom` in its language `n`.
    pub fn jobs_in(&self, zoom: &Zoom, n: usize) -> Vec<Job<'a>> {
        let here = |j: &&Job| j.scene.zoom == zoom.name && (n == 0 || !j.scene.once());
        self.jobs.iter().filter(here).cloned().collect()
    }

    /// How many of the book's pictures it makes.
    pub fn count(&self) -> usize {
        let langs = |j: &Job| if j.scene.once() { 1 } else { self.langs.len() };
        let each: usize = self.jobs.iter().map(|j| j.shots.len() * langs(j)).sum();
        each * self.looks.len()
    }

    /// It in a few words, for the start of a run.
    pub fn said(&self) -> String {
        format!(
            "{} pictures from {} scenes in {} zooms, {} languages and {} looks: about {} min",
            self.count(),
            self.jobs.len(),
            self.zooms().count(),
            self.langs.len(),
            self.looks.len(),
            self.minutes()
        )
    }

    /// It in full, for `--plan` and the result.
    pub fn told(&self) -> Value {
        let scenes: Vec<Value> = self
            .jobs
            .iter()
            .map(|j| json!({ "scene": j.scene.name, "zoom": j.scene.zoom, "takes": j.names() }))
            .collect();
        let once = self.jobs.iter().flat_map(|j| &j.shots).filter(|s| s.once);
        let once: Vec<_> = once.map(|s| &s.name).collect();
        json!({
            "looks": self.looks.iter().map(|l| &l.name).collect::<Vec<_>>(),
            "languages": self.langs.iter().map(|l| &l.name).collect::<Vec<_>>(),
            "scenes": scenes, "once": once, "pictures": self.count(), "minutes": self.minutes(),
        })
    }
}

/// About how long `scene` takes.
fn scene_ms(scene: &Scene, table: &Shots, pace: Pace) -> u64 {
    let t = &table.time;
    let step = |s: &Step| match s {
        Step::Key(_) | Step::Click(_) => pace.go + pace.click,
        Step::Again(times) => u64::from(*times) * (t.again_ms + pace.click),
        Step::Go(_) => pace.go,
        Step::Press => t.lead_ms,
        Step::Until(_) => pace.hold,
        Step::Still | Step::Tell(_) => t.settle_ms,
        Step::Release | Step::Mark(_) | Step::Film => 0,
    };
    let steps: Vec<u64> = scene.steps.iter().map(step).collect();
    total(&[t.scene_s * S, t.clear_ms, total(&steps)])
}

#[cfg(test)]
mod tests;
