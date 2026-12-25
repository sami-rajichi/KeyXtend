//! What a played scene leaves in the folders: every picture is made first, so a scene whose film has a hole is played
//! again before anything is written; then the shelf and the uncut folder get theirs.

use kx_module_api::ports::Rect;
use serde_json::{Value, json};

use super::area;
use super::compose::{Made, Played};
use super::keep::{Keep, Of, ms};
use super::measure;
use super::moment::{Miss, Pick};
use super::plan::Job;
use super::play::Take;
use super::pngs;
use super::pointer::Shape;
use super::shelf::{self, Entry, Shelf};
use super::table::{Moment, Palette, Pointed, Scene, Shot, Spot};
use stamp::stamp;

mod again;
mod stamp;

/// Where the pictures go.
pub struct Out {
    /// The book's.
    pub shelf: Shelf,
    /// The uncut ones and the films, when a folder was named.
    pub keep: Option<Keep>,
    /// When a cut picture takes a palette.
    pub palette: Palette,
    /// How long a film's last picture shows.
    pub rest_ms: u64,
}

/// What the scene was played in.
#[derive(Debug, Clone, Copy)]
pub struct In<'a> {
    /// The language.
    pub lang: &'a str,
    /// The look.
    pub look: &'a str,
}

impl<'a> In<'a> {
    /// The language that the book's picture of `shot` is for.
    fn serves(&self, shot: &Shot) -> &'a str {
        if shot.once { shelf::ALL } else { self.lang }
    }
}

/// What a scene gave.
#[derive(Debug, Default)]
pub struct Stored {
    /// A line for each of the book's pictures.
    pub lines: Vec<Value>,
    /// The moments for the uncut folder alone that its film did not hold, and why.
    pub missed: Vec<Value>,
    /// What an earlier try left that failed and could not be taken away, and why.
    pub left: Vec<String>,
}

/// A moment that was found, with what it shows.
type Found<'a> = (&'a str, &'a str, &'a Moment, Pick);

impl Out {
    /// Stores what `job` takes from `played`. One of the book's pictures that is missed fails the scene; a moment for the
    /// uncut folder alone is only told.
    pub fn store(&self, played: &Played, job: &Job, of: In) -> Result<Stored, Miss> {
        let shots = job.shots.iter().map(|s| Ok((*s, played.make(s)?)));
        let shots: Vec<_> = shots.collect::<Result<_, Miss>>()?;
        let (mut found, mut missed) = (Vec::<Found>::new(), Vec::new());
        for s in &job.stills {
            match played.pick(&s.moment) {
                Ok(pick) => found.push((&s.name, &s.about, &s.moment, pick)),
                Err(miss) => missed.push(json!({
                    "still": s.name, "lang": of.lang, "look": of.look, "why": miss.why,
                })),
            }
        }
        found.extend(
            shots
                .iter()
                .map(|(s, made)| (&*s.name, &*s.about, &s.moment, made.pick)),
        );
        let write = || -> Result<(Vec<Value>, Vec<String>), String> {
            let lines = shots.iter().map(|(shot, made)| {
                self.shelve(shot, made, of)?;
                Ok(line((job.scene, shot), made, of, played))
            });
            let lines = lines.collect::<Result<Vec<_>, String>>()?;
            let keep = self.keep.as_ref();
            let left = keep.map(|keep| self.keep_all(keep, played, job, &found, of));
            Ok((lines, left.transpose()?.unwrap_or_default()))
        };
        let (lines, left) = write().map_err(Miss::end)?;
        Ok(Stored {
            lines,
            missed,
            left,
        })
    }

    /// Keeps the last whole picture and the whole film of the scene `name`, which failed for `why`: the film's name in the
    /// uncut folder; none without a folder or a picture.
    pub fn failed(
        &self,
        played: &Played,
        name: &str,
        why: &str,
        of: In,
    ) -> Result<Option<String>, String> {
        let end = played.film.count().checked_sub(1);
        let (Some(keep), Some(index)) = (&self.keep, end) else {
            return Ok(None);
        };
        let whole = Take {
            from_us: None,
            ..played.take.clone()
        };
        let played = Played {
            take: &whole,
            ..*played
        };
        let (times, pictures) = played.kept();
        let last = times.last().copied().unwrap_or(0);
        let pick = Pick {
            index,
            wanted_us: last,
            shown_us: last,
        };
        let picture = pngs::whole(&played.uncut(&pick).map_err(|m| m.why)?)?;
        let area = played.film.area;
        let film = pngs::film(pictures, &times, (area.w, area.h), self.rest_ms)?;
        let of = Of {
            name,
            lang: of.lang,
            look: of.look,
        };
        let from_us = whole.clocks.pressed_us.unwrap_or(times[0]);
        keep.failed(of, (&picture, &film), why, (&times, from_us))
            .map(Some)
    }

    /// Puts one of the book's pictures on the shelf.
    fn shelve(&self, shot: &Shot, made: &Made, of: In) -> Result<(), String> {
        let marks = made.marks.iter().map(|(n, r)| (n.clone(), shelf::mark(*r)));
        let entry = Entry {
            name: shot.name.clone(),
            lang: of.serves(shot).into(),
            look: of.look.into(),
            size: [made.picture.w, made.picture.h],
            scale: shot.scale,
            real: true,
            marks: marks.collect(),
        };
        let bytes = match shot.soft {
            Some(_) => pngs::whole(&made.picture)?,
            None => pngs::picture(&made.picture, &self.palette)?,
        };
        self.shelf.put(&entry, &bytes)
    }

    /// Keeps the whole box at each of the `found` moments, and the film when the scene's is worth it, in place of what an
    /// earlier try left that failed: what of that could not be taken away.
    fn keep_all(
        &self,
        keep: &Keep,
        played: &Played,
        job: &Job,
        found: &[Found],
        of: In,
    ) -> Result<Vec<String>, String> {
        let named = |name| Of {
            name,
            lang: of.lang,
            look: of.look,
        };
        let left = keep.passed(named(&job.scene.name))?;
        let start = played.film.at_us(0).unwrap_or(0);
        let from_us = played.take.clocks.pressed_us.unwrap_or(start);
        for (name, about, moment, pick) in found {
            let whole = played.uncut(pick).map_err(|m| m.why)?;
            keep.picture(
                named(name),
                &pngs::whole(&whole)?,
                (about, moment, &stamp(played, job.scene, moment)),
                (pick, from_us),
            )?;
        }
        if !job.scene.film {
            return Ok(left);
        }
        let area: Rect = played.film.area;
        let (times, pictures) = played.kept();
        let bytes = pngs::film(pictures, &times, (area.w, area.h), self.rest_ms)?;
        let about: Vec<&str> = found.iter().map(|f| f.1).collect();
        keep.film(
            named(&job.scene.name),
            &bytes,
            &about,
            (&times, from_us),
            played.film.looks().lost(),
        )?;
        Ok(left)
    }
}

/// What a picture's line may hold as measured, each with `true` when it is as wanted.
pub const MEASURED: [&str; 5] = ["ring", "badge", "pointer", "beam", "window"];

/// What the result says of one of the book's pictures: its times, and how what it shows was measured.
fn line((scene, shot): (&Scene, &Shot), made: &Made, of: In, played: &Played) -> Value {
    let (clocks, p) = (&played.take.clocks, &made.pick);
    let from = clocks.pressed_us.unwrap_or(p.wanted_us);
    let mut line = json!({
        "shot": shot.name, "lang": of.serves(shot), "look": of.look, "size": [made.picture.w, made.picture.h],
        "asked_ms": ms(p.wanted_us, from), "shown_ms": ms(p.shown_us, from),
        "clicked_ms": clocks.clicked_us.map(|t| ms(t, from)), "menu_ms": clocks.fired_us.map(|t| ms(t, from)),
    });
    for (what, told) in MEASURED.iter().zip(measured((scene, shot), made, played)) {
        if let Some(told) = told {
            line[what] = told;
        }
    }
    line
}

/// The closing ring, the badge, the pointer that Windows showed, how clearly one sees the thin one, and Settings' place:
/// each when the picture shows it.
fn measured((of, shot): (&Scene, &Shot), made: &Made, played: &Played) -> [Option<Value>; 5] {
    let (p, off_by) = (&made.pick, played.off_by);
    let ring = matches!(shot.moment, Moment::Hold(_)).then(|| {
        let place = played.place(&Spot::Ring, p, true);
        measure::told(played.ring_drawn(p), place, off_by)
    });
    let badge = shot.marks.values().any(|spot| *spot == Spot::Badge);
    let badge = badge.then(|| {
        let read = played.take.read(&Spot::Badge, p.wanted_us);
        let held = played.desk(p).is_some_and(super::desk::Desk::holding);
        let told = if held { measure::worded } else { measure::told };
        told(read, played.badge(p), off_by)
    });
    let want = match shot.pointer {
        Pointed::Beam => Shape::Beam,
        _ => Shape::Arrow,
    };
    let look = played.take.look(p.wanted_us);
    let pointer = measure::same(look.and_then(|l| l.shape.as_ref()), &want);
    let beam = (shot.pointer == Pointed::Beam)
        .then(|| measure::least(made.contrast.map(f64::from), played.contrast));
    let window = shot.crop.spot().of_panel().then(|| {
        let around = |place| {
            look?
                .windows
                .iter()
                .copied()
                .find(|w| area::holds(*w, place))
        };
        let got = played.place(shot.crop.spot(), p, false).and_then(around);
        measure::told(got, stands(played, of, p), off_by)
    });
    [ring, badge, Some(pointer), beam, window]
}

/// Where the window of the app that is not its keyboard must stand in the picture `p` of `scene`: one that comes up by itself
/// as the view that showed then has it, else Settings.
fn stands(played: &Played, scene: &Scene, p: &Pick) -> Option<Rect> {
    let view = played.take.look(p.wanted_us).and_then(|l| l.view);
    let Some(view) = view.filter(|v| v.on.pops()) else {
        return played.stands.settings.as_ref().map(|w| w.at);
    };
    if let Some(at) = view.over(played.film.area, played.app) {
        return Some(at);
    }
    let by = played
        .desk(p)
        .and_then(|d| played.stands.by(view, scene, d));
    played.stands.popped(view.on, view.size?, by).ok()
}

#[cfg(test)]
mod tests;
