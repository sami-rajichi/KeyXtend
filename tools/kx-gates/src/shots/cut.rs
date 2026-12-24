//! Where a picture lies on the screen and how large it becomes, and the cutting itself: whole pixels when the size
//! stays, else each new pixel is the mean of all it covers, so no thin line is lost.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use super::area::{self, len, whole};
use super::paint::{Canvas, PIXEL};
use super::table::{Crop, Reads, Split};

mod gap;

pub use gap::{Gap, softened};

/// A picture's box on the screen and its size in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    /// The box on the screen.
    pub from: Rect,
    /// The picture's width and height.
    pub to: (i32, i32),
    /// What it leaves out of the box, when it shows two parts of it.
    pub gap: Option<Gap>,
}

/// Pixels to a unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// To one of the picture's.
    pub page: f64,
    /// To one of the app's.
    pub app: f64,
    /// App units of the page's ground between the two parts of a picture.
    pub out: f64,
}

impl Grid {
    /// How a picture of `size` pixels shows `split`: the box's size, and what is left out of it.
    fn gap(&self, split: Split, size: [i32; 2]) -> ([i32; 2], Gap) {
        let [at, of, ground] = [split.left, split.of, self.out].map(|v| whole(v * self.app));
        let way = usize::from(split.down);
        let mut all = size;
        all[way] = of;
        let gap = Gap {
            at,
            skip: of - (size[way] - ground),
            ground,
            down: split.down,
            fade: split.fade.map(|v| whole(v * self.page)),
        };
        (all, gap)
    }
}

impl Cut {
    /// The cut that `crop` asks for around `thing` on `grid`, as `reads` has it.
    pub fn new(crop: &Crop, thing: Rect, grid: Grid, reads: Reads) -> Self {
        let px = |units: u32| whole(f64::from(units) * grid.page);
        match crop {
            Crop::Fit(f) => {
                let from = area::grown(thing, whole(f64::from(thing.w) * f.rim));
                let to = f.wide.map_or((from.w, from.h), |wide| {
                    let (w, high) = (px(wide), f64::from(from.h) / f64::from(from.w.max(1)));
                    (w, whole(f64::from(w) * high))
                });
                Self {
                    from,
                    to,
                    gap: None,
                }
            }
            Crop::Page(p) => {
                let [w, h] = p.size.map(px);
                let place = p.place(f64::from(w) / grid.app, reads);
                let at = area::point(thing, place.point);
                let [left, top] = place.put.map(|v| whole(v * grid.app));
                let split = place.split.map(|s| grid.gap(s, [w, h]));
                let [wide, high] = split.map_or([w, h], |(all, _)| all);
                Self {
                    from: area::rect(at.x - left, at.y - top, wide, high),
                    to: (w, h),
                    gap: split.map(|(_, gap)| gap),
                }
            }
        }
    }

    /// The box `r` on the screen as it lies in the picture, in whole pixels; none unless all of it does.
    pub fn mark(&self, r: Rect) -> Option<Rect> {
        if !area::holds(self.from, r) {
            return None;
        }
        let near = |v: i32, to: i32, from: i32| {
            whole(f64::from(v) * f64::from(to) / f64::from(from.max(1)))
        };
        let r = area::within(r, self.from);
        if let Some(gap) = self.gap {
            return gap.mark(r);
        }
        let (wide, high) = self.to;
        let across = |v| near(v, wide, self.from.w);
        let down = |v| near(v, high, self.from.h);
        let (left, top) = (across(r.x), down(r.y));
        let size = (across(r.x + r.w) - left, down(r.y + r.h) - top);
        Some(area::rect(left, top, size.0, size.1))
    }

    /// What of the box `r` on the screen lies in the picture, as `mark` gives it.
    pub fn part(&self, r: Rect) -> Option<Rect> {
        let mut r = area::meet(self.from, r)?;
        if let Some(gap) = self.gap {
            let kept = gap.kept(area::within(r, self.from));
            let (x, y) = (self.from.x + kept.x, self.from.y + kept.y);
            r = area::rect(x, y, kept.w, kept.h);
        }
        self.mark(r).filter(|r| r.w > 0 && r.h > 0)
    }

    /// The box `r` on the screen lies in the picture, at least in part.
    pub fn shows(&self, r: Rect) -> bool {
        let out = |gap: Gap| gap.drops(area::within(r, self.from));
        area::meet(r, self.from).is_some() && !self.gap.is_some_and(out)
    }

    /// The picture shows only one end of the box `r` on the screen between its two parts, or fades it there, over `fade`
    /// pixels unless its gap says otherwise; `doubt` pixels off count too.
    pub fn tears(&self, r: Rect, fade: f64, doubt: i32) -> bool {
        let over = |gap: Gap| gap.fade.unwrap_or(whole(fade.ceil())) + doubt;
        self.gap
            .is_some_and(|gap| gap.tears(area::within(r, self.from), over(gap)))
    }

    /// Where on the screen one can read all of the picture, whose page fades its edges over `fade` pixels.
    pub fn clear(&self, fade: f64) -> Rect {
        let shrunk = self.gap.map_or_else(
            || f64::from(self.from.w) / f64::from(self.to.0.max(1)),
            |_| 1.0,
        );
        area::grown(self.from, -whole((fade * shrunk).ceil()))
    }

    /// The picture, from `film`, a picture of the box `area` on the screen, with the ground and the fading `on` between two
    /// parts; refused when some of it was not copied.
    pub fn take(&self, film: &Canvas, area: Rect, on: (Rgba, f64)) -> Result<Canvas, String> {
        if !area::holds(area, self.from) {
            return Err(format!(
                "the picture reaches past the copied box: {:?} is not in {area:?}",
                self.from
            ));
        }
        let part = area::within(self.from, area);
        if let Some(gap) = self.gap {
            return Ok(gap.join(film, part, on));
        }
        let bgra = super::film::piece(&film.bgra, film.w, part);
        let cut = Canvas {
            w: part.w,
            h: part.h,
            bgra,
        };
        Ok(if (part.w, part.h) == self.to {
            cut
        } else {
            shrunk(&cut, self.to)
        })
    }
}

/// The spans of old pixels that make each of `to` new ones out of `from`: the pixel and how much of it counts.
fn spans(from: i32, to: i32) -> Vec<Vec<(usize, f64)>> {
    let step = f64::from(from) / f64::from(to.max(1));
    let span = |n: i32| {
        let (lo, hi) = (f64::from(n) * step, f64::from(n + 1) * step);
        let share = |p: i32| hi.min(f64::from(p + 1)) - lo.max(f64::from(p));
        let last = whole(hi.ceil()).min(from);
        (whole(lo.floor())..last)
            .map(|p| (len(p), share(p)))
            .filter(|(_, s)| *s > 0.0)
            .collect()
    };
    (0..to).map(span).collect()
}

/// `c` at the size `to`, each new pixel the mean of the old ones it covers.
fn shrunk(c: &Canvas, to: (i32, i32)) -> Canvas {
    let (across, down) = (spans(c.w, to.0), spans(c.h, to.1));
    let mut bgra = Vec::with_capacity(len(to.0) * len(to.1) * PIXEL);
    for rows in &down {
        for cols in &across {
            let (mut sum, mut all) = ([0.0; PIXEL], 0.0);
            for (y, tall) in rows {
                for (x, wide) in cols {
                    let at = (y * len(c.w) + x) * PIXEL;
                    let share = tall * wide;
                    all += share;
                    for (s, v) in sum.iter_mut().zip(&c.bgra[at..at + PIXEL]) {
                        *s += f64::from(*v) * share;
                    }
                }
            }
            bgra.extend(sum.map(|s| byte(s / all)));
        }
    }
    Canvas {
        w: to.0,
        h: to.1,
        bgra,
    }
}

/// `v` as a channel.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` stops at the ends of the range."
)]
fn byte(v: f64) -> u8 {
    v.round() as u8
}

#[cfg(test)]
mod tests;
