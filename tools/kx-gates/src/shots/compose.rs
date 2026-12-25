//! Makes the pictures of a played scene out of its film: finds each moment, cuts the box, lays the pointer in and
//! works out the marks. It touches neither the screen nor a file.

use kx_module_api::ports::{Point, Rect};
use kx_theme::Rgba;

use super::area;
use super::cut::{Cut, Grid, softened};
use super::desk::{self, Desk};
use super::film::Film;
use super::keep::ms;
use super::moment::{Clocks, Miss, Pick, Speeds, pick};
use super::paint::Canvas;
use super::place::Place;
use super::play::Take;
use super::pointer::Sprites;
use super::ring::Ring;
use super::table::{Moment, Pointed, Reads, Scene, Shot, Spot};

mod rules;

/// A played scene with all that its pictures need.
#[derive(Clone, Copy)]
pub struct Played<'a> {
    /// Its film.
    pub film: &'a Film,
    /// What its steps left.
    pub take: &'a Take,
    /// Each desk that showed since it began, with its time.
    pub desks: &'a [(i64, Desk)],
    /// The app's own times.
    pub speeds: Speeds,
    /// The ring's sizes.
    pub ring: Ring,
    /// The pointers that are laid in.
    pub pointers: &'a Sprites,
    /// Pixels to a unit of the app.
    pub app: f64,
    /// The widest hole around a moment of a movement, in ms.
    pub gap_ms: u64,
    /// The language and the look that show.
    pub reads: Reads<'a>,
    /// The share of a marked thing that must have been drawn.
    pub shown: f64,
    /// Pixels a measured box may be off.
    pub off_by: i32,
    /// Pixels that must be free besides around what the edge or a word could touch: none on the screen, which shows it.
    pub doubt: i32,
    /// The page fades its pictures' edges over so many page units.
    pub fade: f64,
    /// Of a word that lies only in the outermost of them, so many wide, nothing is seen.
    pub unseen: f64,
    /// The least contrast of the thin pointer with what lies under it.
    pub contrast: f64,
    /// Where the app's windows must stand.
    pub stands: &'a Place,
    /// The page's ground between two parts of a picture, and how many app units of it.
    pub ground: Rgba,
    /// See `ground`.
    pub out: f64,
}

/// A picture's place in the film, before it is cut.
pub struct Framed {
    /// Its moment.
    pub pick: Pick,
    /// Its box.
    pub cut: Cut,
    /// The boxes on the screen of all it marks, by name.
    places: Vec<(String, Spot, Rect)>,
}

/// One cut picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    /// It.
    pub picture: Canvas,
    /// Its marks, by name.
    pub marks: Vec<(String, Rect)>,
    /// Its moment.
    pub pick: Pick,
    /// How clearly one sees the thin pointer in it, when it shows that one.
    pub contrast: Option<f32>,
}

impl Played<'_> {
    /// The clocks of the steps.
    fn clocks(&self) -> &Clocks {
        &self.take.clocks
    }

    /// The picture of the film that shows `m`.
    pub fn pick(&self, m: &Moment) -> Result<Pick, Miss> {
        pick(self.film, m, self.clocks(), &self.speeds, self.gap_ms)
    }

    /// The share of the burst's time that is gone in the picture `p`; it starts as its right-click goes out.
    fn bursting(&self, p: &Pick) -> Option<f64> {
        let gone = ms(p.shown_us, self.clocks().clicked_us?) / self.speeds.burst;
        (0.0..=1.0).contains(&gone).then_some(gone)
    }

    /// Where `spot` was in the picture `p`; a thing on the desk with its name when `named`.
    pub fn place(&self, spot: &Spot, p: &Pick, named: bool) -> Option<Rect> {
        let press = self.take.pressed_at;
        match spot {
            Spot::Pointer => self
                .film
                .pointer(p.index)
                .map(|at| area::rect(at.x, at.y, 0, 0)),
            Spot::Ring => press.map(|at| self.ring.whole(at, self.app)),
            Spot::Burst => Some(self.ring.burst(press?, self.app, self.bursting(p)?)),
            _ if spot.of_app() => self.take.app(spot, p.wanted_us),
            _ => {
                let desk = desk::at(self.desks, p.wanted_us)?;
                if named {
                    desk.whole_of(spot)
                } else {
                    desk.sheet_of(spot)
                }
            }
        }
    }

    /// How many pixels of each edge of `shot` one cannot read, as the page fades them, or the picture itself.
    fn fades(&self, shot: &Shot) -> f64 {
        shot.soft.unwrap_or(self.fade) * shot.scale
    }

    /// The desk in the picture `p`.
    pub fn desk(&self, p: &Pick) -> Option<&Desk> {
        desk::at(self.desks, p.wanted_us)
    }

    /// Where the badge must lie in the picture `p`, by the theme, without its word.
    pub fn badge(&self, p: &Pick) -> Option<Rect> {
        let at = self.film.pointer(p.index)?;
        Some(self.ring.badge(at, self.app))
    }

    /// Where `spot`, the mark `name`, was in the picture `p` cut as `cut`; refused unless it lies whole in it, or in
    /// part when it may be `cut_off`.
    fn mark(
        &self,
        (name, spot): (&String, &Spot),
        p: &Pick,
        cut: &Cut,
        cut_off: bool,
    ) -> Result<Rect, Miss> {
        let told = |why: &str| format!("the mark {name} {why}");
        let place = self.place(spot, p, true);
        let place = place.ok_or_else(|| Miss::hole(told("is not there at its moment")))?;
        let inside = if cut_off {
            cut.part(place)
        } else {
            cut.mark(area::grown(place, self.doubt))
        };
        inside.map(|_| place).ok_or_else(|| Miss {
            why: told("does not lie whole in the picture"),
            // Only the burst grows, so an earlier picture may hold it.
            again: *spot == Spot::Burst,
        })
    }

    /// Where `shot` lies in the picture `p` of the film.
    fn cut(&self, shot: &Shot, p: &Pick) -> Result<Cut, Miss> {
        let around = shot.crop.spot();
        let none = || Miss::end(format!("{around:?} was not there to cut around"));
        let thing = self.place(around, p, false).ok_or_else(none)?;
        let grid = Grid {
            page: shot.scale,
            app: self.app,
            out: self.out,
        };
        Ok(Cut::new(&shot.crop, thing, grid, self.reads))
    }

    /// The thin pointer showed in picture `n`: over the line of text, where no window of the app lies.
    fn beam(&self, n: usize) -> bool {
        let (Some(at), Some(at_us)) = (self.film.pointer(n), self.film.at_us(n)) else {
            return false;
        };
        let look = self.take.look(at_us);
        let under = look.is_some_and(|l| l.windows.iter().any(|w| area::over(*w, at)));
        !under && desk::at(self.desks, at_us).is_some_and(|d| d.beam(at))
    }

    /// The whole box at a moment, with the pointer laid in where it was.
    pub fn uncut(&self, p: &Pick) -> Result<Canvas, Miss> {
        let mut whole = self.bare(p)?;
        self.point(&mut whole, p.index);
        Ok(whole)
    }

    /// The whole box at a moment as the screen handed it over, without a pointer.
    fn bare(&self, p: &Pick) -> Result<Canvas, Miss> {
        let none = || Miss::end("the film lost a picture");
        self.film.picture(p.index).ok_or_else(none)
    }

    /// Where the pointer was in picture `n`, from the film's corner.
    fn tip(&self, n: usize) -> Option<Point> {
        let (at, from) = (self.film.pointer(n)?, self.film.area);
        Some(area::moved_point(at, -from.x, -from.y))
    }

    /// Lays the pointer into picture `n` as it was then.
    fn point(&self, on: &mut Canvas, n: usize) {
        if let Some(at) = self.tip(n) {
            self.pointers.of(self.beam(n)).lay(on, at);
        }
    }

    /// The pictures of the kept film with their times, the pointer laid in each.
    pub fn kept(&self) -> (Vec<i64>, impl Iterator<Item = Canvas> + '_) {
        let from_us = self.take.from_us.unwrap_or(i64::MIN);
        let from = self.film.showing(from_us).unwrap_or(0);
        let times = (from..self.film.count()).filter_map(|n| self.film.at_us(n));
        let pictures = self
            .film
            .play(from)
            .enumerate()
            .map(move |(n, (_, mut c))| {
                self.point(&mut c, from + n);
                c
            });
        (times.collect(), pictures)
    }

    /// Where the picture of `shot` lies in the film with all it marks; refused when it cannot hold what the page needs.
    /// A miss names the shot.
    pub fn framed(&self, shot: &Shot) -> Result<Framed, Miss> {
        let framed = || {
            let pick = self.pick(&shot.moment)?;
            let cut = self.cut(shot, &pick)?;
            let marks = shot.marks(self.reads.rtl).map(|(name, spot)| {
                let part = shot.cuts.contains(name);
                let place = self.mark((name, spot), &pick, &cut, part)?;
                Ok((name.clone(), spot.clone(), place))
            });
            let places = marks.collect::<Result<_, _>>()?;
            self.holds_well(shot, &pick, &cut)?;
            Ok(Framed { pick, cut, places })
        };
        framed().map_err(|miss| named(shot, miss))
    }

    /// The picture of `shot`, cut, with its marks; a miss names the shot.
    pub fn make(&self, shot: &Shot) -> Result<Made, Miss> {
        let framed = self.framed(shot)?;
        self.made(shot, &framed).map_err(|miss| named(shot, miss))
    }

    /// Cuts what `framed` says and holds its marks against the film.
    fn made(&self, shot: &Shot, framed: &Framed) -> Result<Made, Miss> {
        let pick = &framed.pick;
        for (name, spot, place) in &framed.places {
            // What lies beside a thing on the bare ground is there once the thing is.
            let of = spot.beside().unwrap_or(spot);
            let there = self.place(of, pick, true).filter(|_| of != spot);
            if !self.shows(of, there.unwrap_or(*place), pick) {
                return Err(Miss::hole(format!(
                    "the mark {name} is not on the screen yet at its moment"
                )));
            }
        }
        let bare = self.bare(pick)?;
        let tip = self.tip(pick.index);
        let beam = tip.filter(|_| shot.pointer == Pointed::Beam);
        let made = self.cut_from(&self.uncut(pick)?, shot, framed);
        Ok(Made {
            contrast: beam.map(|at| self.pointers.beam.contrast(&bare, at)),
            ..made.map_err(Miss::end)?
        })
    }

    /// The picture of `shot` as `framed` cuts it out of the box `uncut`, with its marks; refused when that box is not the
    /// scene's.
    pub fn cut_from(&self, uncut: &Canvas, shot: &Shot, framed: &Framed) -> Result<Made, String> {
        let area = self.film.area;
        if (uncut.w, uncut.h) != (area.w, area.h) {
            return Err(format!(
                "the uncut picture is {} by {} and the scene's box {} by {}",
                uncut.w, uncut.h, area.w, area.h
            ));
        }
        let (cut, on) = (&framed.cut, (self.ground, self.fade * shot.scale));
        let marks = framed.places.iter();
        let marks = marks.filter_map(|(name, _, place)| Some((name.clone(), cut.part(*place)?)));
        let picture = cut.take(uncut, area, on)?;
        Ok(Made {
            marks: marks.collect(),
            picture: match shot.soft {
                Some(_) => softened(&picture, self.ground, self.fades(shot)),
                None => picture,
            },
            pick: framed.pick,
            contrast: None,
        })
    }
}

/// `miss` with the name of `shot` before it.
fn named(shot: &Shot, mut miss: Miss) -> Miss {
    miss.why = format!("{}: {}", shot.name, miss.why);
    miss
}

/// The box a scene copies, around where its thing is before the steps, at `app` pixels to a unit, as `reads` has it.
pub fn area_of(scene: &Scene, thing: Rect, app: f64, reads: Reads) -> Rect {
    let grid = Grid {
        page: app,
        app,
        out: 0.0,
    };
    Cut::new(&scene.area, thing, grid, reads).from
}

#[cfg(test)]
pub mod tests;
