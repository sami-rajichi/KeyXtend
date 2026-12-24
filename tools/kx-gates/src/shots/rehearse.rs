//! Plays what a run would take on a made-up stage before anything opens, so a picture that cannot hold what the page
//! needs is refused there and costs nobody a run. What only the app knows, such as how long its words are, is for the run.

use kx_module_api::ports::Rect;
use kx_theme::Look;

use super::area;
use super::compose::Played;
use super::film::Film;
use super::harvest::In;
use super::moment::when;
use super::plan::{Job, Plan};
use super::play::{Stage, Take, play};
use super::rig::{Rig, Set};
use super::table::{Lang, Look as Named, Reads, Shot};

pub mod stage;

use stage::Dry;

/// The film of `job`'s scene as played on `dry`, without a picture: one look at each way of the pointer and at each moment.
fn film(rig: &Rig, job: &Job, dry: &Dry, take: &Take, area: Rect) -> Film {
    let shots = job.shots.iter().map(|s| &s.moment);
    let moments = shots.chain(job.stills.iter().map(|s| &s.moment));
    let moments = moments.filter_map(|m| when(m, &take.clocks, &rig.speeds).ok());
    let mut all = dry.ways.clone();
    for at_us in moments {
        let last = all.iter().rev().find(|(t, _)| *t <= at_us).map(|(_, p)| *p);
        all.extend(last.map(|p| (at_us, p)));
        all.sort_by_key(|(t, _)| *t);
    }
    Film::unseen(area, &all)
}

/// Why `shot` cannot be cut out of the scene's box as `played`; none when it can.
fn refusal(played: &Played, shot: &Shot) -> Option<String> {
    let area = played.film.area;
    let cut = match played.framed(shot) {
        Ok(framed) => framed.cut,
        Err(miss) => return Some(miss.why),
    };
    let inside = area::holds(area, area::grown(cut.from, played.doubt));
    (!inside).then(|| {
        format!(
            "{}: the picture {:?} reaches past the scene's box {area:?}",
            shot.name, cut.from
        )
    })
}

/// Why the pictures of `job` that are not as needed as `played` are refused.
fn refusals(played: &Played, job: &Job) -> Vec<String> {
    let shots = job.shots.iter().filter_map(|shot| refusal(played, shot));
    let stills = job.stills.iter();
    let stills = stills.filter_map(|s| played.pick(&s.moment).err().map(|miss| miss.why));
    shots.chain(stills).collect()
}

/// Plays `job` in `lang` and `look`, worn as the theme and mode `dress`, on `rig`, and gives what `then` makes of it. Refused
/// when its box is not as needed, or a step does not go.
fn acted<T>(
    rig: &Rig,
    job: &Job,
    lang: &Lang,
    (look, dress): (&Named, (&Look, (&str, &str))),
    then: impl FnOnce(&Played) -> T,
) -> Result<T, String> {
    let (mut dry, rtl) = Dry::new(rig, job.scene, lang, dress)?;
    let thing = dry.find(job.scene.area.spot())?;
    let reads = Reads {
        lang: &lang.name,
        look: &look.name,
        rtl,
    };
    let area = rig.area(job.scene, thing, reads)?;
    dry.area = area;
    let mut take = play(job.scene, &mut dry, rtl)?;
    dry.left()?;
    take.clocks.fired_us = take.clocks.clicked_us;
    let film = film(rig, job, &dry, &take, area);
    let played = Played {
        doubt: rig.set.table.app.doubt,
        ..rig.played(&film, &take, &dry.desks, (reads, look.ground))
    };
    Ok(then(&played))
}

/// Rehearses all that `plan` takes, with what `set` says: refused with every picture that a run could not make.
pub fn all(set: Set, plan: &Plan) -> Result<(), String> {
    each(set, plan, |played, job, _| refusals(played, job))
}

/// Plays each scene that `plan` takes, with what `set` says, and has `then` do its part; all that it refuses is told, each on
/// a line of its own with the scene, the language and the look.
pub fn each(
    set: Set,
    plan: &Plan,
    then: impl Fn(&Played, &Job, In) -> Vec<String>,
) -> Result<(), String> {
    let mut refused = Vec::new();
    for zoom in plan.zooms() {
        let rig = Rig::new(set, zoom)?;
        for look in &plan.looks {
            let dress = zoom.dress(look);
            let theme = set.themes.find(dress.0).ok_or("no such theme")?;
            for (n, lang) in plan.langs.iter().enumerate() {
                for job in plan.jobs_in(zoom, n) {
                    let of = In {
                        lang: &lang.name,
                        look: &look.name,
                    };
                    let worn = (*look, (&theme.look, dress));
                    let told = acted(&rig, &job, lang, worn, |p| then(p, &job, of));
                    let named = |e| format!("{} {} {}: {e}", job.scene.name, lang.name, look.name);
                    refused.extend(told.unwrap_or_else(|e| vec![e]).into_iter().map(named));
                }
            }
        }
    }
    if refused.is_empty() {
        return Ok(());
    }
    Err(refused.join("\n"))
}

#[cfg(test)]
mod tests;
