//! The pen: filled boxes, a hairline, a soft shadow, and a shape of straight sides with its outline.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use super::Canvas;
use crate::shots::area::{self, whole};

/// A corner of a shape, in units from its box's corner.
pub type Spot2 = (f64, f64);

/// How many times each pixel is looked at along each side to see how much of it a shape covers.
const FINE: i32 = 4;

/// Draws on a canvas.
pub struct Pen<'a> {
    /// The canvas.
    pub on: &'a mut Canvas,
    /// Pixels to a unit.
    pub scale: f64,
}

impl Pen<'_> {
    /// Fills `r` with `colour` as strong as `share`.
    pub fn fill(&mut self, r: Rect, colour: Rgba, share: f32) {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                self.on.lay(x, y, colour, share);
            }
        }
    }

    /// Draws a line `wide` pixels thick just inside `r`.
    pub fn frame(&mut self, r: Rect, wide: i32, colour: Rgba, share: f32) {
        let sides = [
            area::rect(r.x, r.y, r.w, wide),
            area::rect(r.x, r.y + r.h - wide, r.w, wide),
            area::rect(r.x, r.y + wide, wide, r.h - 2 * wide),
            area::rect(r.x + r.w - wide, r.y + wide, wide, r.h - 2 * wide),
        ];
        for side in sides {
            self.fill(side, colour, share);
        }
    }

    /// Lays the shadow of `r`: `fall` units lower, fading out over `reach` units from `share` at its edge.
    pub fn shadow(&mut self, r: Rect, [fall, reach]: [f64; 2], share: f32, colour: Rgba) {
        let (fall, reach) = (whole(fall * self.scale), whole(reach * self.scale).max(1));
        let low = area::moved(r, 0, fall);
        let out = area::grown(low, reach);
        for y in out.y..out.y + out.h {
            for x in out.x..out.x + out.w {
                let dx = (low.x - x).max(x - (low.x + low.w - 1)).max(0);
                let dy = (low.y - y).max(y - (low.y + low.h - 1)).max(0);
                let left = 1.0 - f64::from(dx).hypot(f64::from(dy)) / f64::from(reach);
                if left > 0.0 {
                    self.on.lay(x, y, colour, share * strength(left * left));
                }
            }
        }
    }

    /// Fills the shape with the corners `round`, in units in the box `r`, with a colour of some strength, and draws its
    /// outline: the line's colour, its strength and its thickness in units. `flip` mirrors it in its box.
    pub fn shape(
        &mut self,
        r: Rect,
        flip: bool,
        round: &[Spot2],
        (colour, share): (Rgba, f32),
        (ink, ink_share, line): (Rgba, f32, f64),
    ) {
        let wide = f64::from(r.w);
        let corner = |&(x, y): &Spot2| {
            let (x, y) = (x * self.scale, y * self.scale);
            (if flip { wide - x } else { x }, y)
        };
        let round: Vec<Spot2> = round.iter().map(corner).collect();
        let line = line * self.scale;
        for y in 0..r.h {
            for x in 0..r.w {
                let (inside, edge) = covered(&round, (x, y), line);
                self.on.lay(r.x + x, r.y + y, colour, inside * share);
                self.on.lay(r.x + x, r.y + y, ink, edge * ink_share);
            }
        }
    }
}

/// `v`, a share, as the strength a colour is laid with.
#[allow(
    clippy::cast_possible_truncation,
    reason = "A share needs no more than an f32 holds."
)]
fn strength(v: f64) -> f32 {
    v.clamp(0.0, 1.0) as f32
}

/// How much of pixel `(x, y)` lies in the shape `round`, and how much within `line` of its sides.
fn covered(round: &[Spot2], (x, y): (i32, i32), line: f64) -> (f32, f32) {
    let (mut inside, mut edge) = (0, 0);
    let step = |n: i32| (f64::from(n) + 0.5) / f64::from(FINE);
    for sy in 0..FINE {
        for sx in 0..FINE {
            let p = (f64::from(x) + step(sx), f64::from(y) + step(sy));
            if holds(round, p) {
                inside += 1;
                edge += i32::from(near(round, p) < line);
            }
        }
    }
    let share = |n: i32| strength(f64::from(n) / f64::from(FINE * FINE));
    (share(inside), share(edge))
}

/// The sides of the shape `round`, corner to corner.
fn sides(round: &[Spot2]) -> impl Iterator<Item = (Spot2, Spot2)> + '_ {
    let next = round.iter().cycle().skip(1);
    round.iter().zip(next).map(|(a, b)| (*a, *b))
}

/// `p` lies in the shape `round`: a line from it crosses its sides an odd number of times.
fn holds(round: &[Spot2], p: Spot2) -> bool {
    let crosses = |&(a, b): &(Spot2, Spot2)| {
        (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0
    };
    sides(round).filter(crosses).count() % 2 == 1
}

/// How far `p` is from the nearest side of the shape `round`.
fn near(round: &[Spot2], p: Spot2) -> f64 {
    let far = |(a, b): (Spot2, Spot2)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let along = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
        let t = along.clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    };
    sides(round).map(far).fold(f64::INFINITY, f64::min)
}
