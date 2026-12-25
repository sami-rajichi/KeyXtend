//! A picture of two parts of one panel: what it leaves out between them, and the page's ground there.

use kx_module_api::ports::Rect;
use kx_theme::Rgba;

use crate::shots::area::{self, whole};
use crate::shots::film::piece;
use crate::shots::paint::{Canvas, PIXEL};

/// What a picture leaves out, in whole pixels, which are as large in it as on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Where the left part ends, from the box's left.
    pub at: i32,
    /// How much of the screen is left out from there.
    pub skip: i32,
    /// How much of the page's ground stands there instead.
    pub ground: i32,
    /// The parts lie one under the other, so all of this counts from the box's upper edge.
    pub down: bool,
    /// How much of each inner edge goes over into the ground, when it has a number of its own.
    pub fade: Option<i32>,
}

impl Gap {
    /// `r`, with its sides changed about when the parts lie one under the other.
    fn along(&self, r: Rect) -> Rect {
        if self.down {
            area::rect(r.y, r.x, r.h, r.w)
        } else {
            r
        }
    }

    /// Where the pixel edge `x` of the box lies in the picture; none for one that is left out.
    fn across(&self, x: i32) -> Option<i32> {
        if x <= self.at {
            return Some(x);
        }
        (x >= self.at + self.skip).then(|| x - self.skip + self.ground)
    }

    /// Where `r` of the box lies in the picture; none when an edge of it is left out.
    pub fn mark(&self, r: Rect) -> Option<Rect> {
        let r = self.along(r);
        let (from, to) = (self.across(r.x)?, self.across(r.x + r.w)?);
        Some(self.along(area::rect(from, r.y, to - from, r.h)))
    }

    /// What of `r` in the box is not left out; its size is less than nothing when all of it is.
    pub fn kept(&self, r: Rect) -> Rect {
        let r = self.along(r);
        let (left, right) = (self.at, self.at + self.skip);
        let out = |x: i32| x > left && x < right;
        let (mut from, mut to) = (r.x, r.x + r.w);
        if out(from) || from == left {
            from = right;
        }
        if out(to) || to == right {
            to = left;
        }
        self.along(area::rect(from, r.y, to - from, r.h))
    }

    /// All of `r` in the box is left out.
    pub fn drops(&self, r: Rect) -> bool {
        let r = self.along(r);
        r.x >= self.at && r.x + r.w <= self.at + self.skip
    }

    /// Some of `r` in the box is left out, or lies where an inner edge goes over into the ground for `fade` pixels.
    pub fn tears(&self, r: Rect, fade: i32) -> bool {
        let r = self.along(r);
        r.x < self.at + self.skip + fade && r.x + r.w > self.at - fade
    }

    /// The picture of the box `from` on `film`, a picture of the screen from the box's own corner on: both parts with the
    /// ground of `on` between them, into which each inner edge goes over as the page has its outer ones do: for its number
    /// of pixels, unless the gap has its own.
    pub fn join(&self, film: &Canvas, from: Rect, (ground, fade): (Rgba, f64)) -> Canvas {
        let on = (ground, self.fade.map_or(fade, f64::from));
        let part = Canvas {
            w: from.w,
            h: from.h,
            bgra: piece(&film.bgra, film.w, from),
        };
        if self.down {
            turned(&self.beside(&turned(&part), on))
        } else {
            self.beside(&part, on)
        }
    }

    /// The picture of the box `film` whose parts lie side by side.
    fn beside(&self, film: &Canvas, (on, fade): (Rgba, f64)) -> Canvas {
        let bytes = |x: i32| area::len(x) * PIXEL;
        let paper = [on.b, on.g, on.r, u8::MAX];
        let ground = paper.repeat(area::len(self.ground));
        let mut bgra = Vec::with_capacity(film.bgra.len());
        for row in film.bgra.chunks_exact(bytes(film.w)) {
            let mut first = row[..bytes(self.at)].to_vec();
            let mut last = row[bytes(self.at + self.skip)..].to_vec();
            fades(&mut first, paper, fade, true);
            fades(&mut last, paper, fade, false);
            bgra.append(&mut first);
            bgra.extend(&ground);
            bgra.append(&mut last);
        }
        Canvas {
            w: film.w - self.skip + self.ground,
            h: film.h,
            bgra,
        }
    }
}

/// `of` with each of its edges going over into the ground `on` for `fade` pixels.
pub fn softened(of: &Canvas, on: Rgba, fade: f64) -> Canvas {
    let paper = [on.b, on.g, on.r, u8::MAX];
    let sides = |of: &Canvas| {
        let mut c = turned(of);
        for row in c.bgra.chunks_exact_mut(area::len(c.w) * PIXEL) {
            fades(row, paper, fade, true);
            fades(row, paper, fade, false);
        }
        c
    };
    sides(&sides(of))
}

/// `of` with each of its rows as a column.
fn turned(of: &Canvas) -> Canvas {
    let (w, h) = (area::len(of.w), area::len(of.h));
    let dots = (0..w).flat_map(|x| (0..h).map(move |y| (y * w + x) * PIXEL));
    Canvas {
        w: of.h,
        h: of.w,
        bgra: dots
            .flat_map(|at| of.bgra[at..at + PIXEL].to_vec())
            .collect(),
    }
}

/// Has the last `fade` pixels of `row`, or its first ones unless `last`, go over into `paper`.
fn fades(row: &mut [u8], paper: [u8; PIXEL], fade: f64, last: bool) {
    let count = row.len() / PIXEL;
    for (n, dot) in row.as_chunks_mut::<PIXEL>().0.iter_mut().enumerate() {
        let from = if last { count - 1 - n } else { n };
        let share = (f64::from(area::coord(from)) + 0.5) / fade;
        if share >= 1.0 {
            continue;
        }
        for (v, p) in dot.iter_mut().zip(paper) {
            let mixed = f64::from(p) + (f64::from(*v) - f64::from(p)) * share;
            *v = u8::try_from(whole(mixed)).unwrap_or(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4 pixels, 10 left out, 3 of ground, then the rest.
    const GAP: Gap = Gap {
        at: 4,
        skip: 10,
        ground: 3,
        down: false,
        fade: None,
    };

    #[test]
    fn what_lies_after_the_gap_moves_to_the_left_and_what_is_left_out_has_no_place() {
        let at: Vec<_> = [0, 4, 5, 13, 14, 20].map(|x| GAP.across(x)).to_vec();
        assert_eq!(at, [Some(0), Some(4), None, None, Some(7), Some(13)]);
        let kept = |from: i32, to: i32| {
            let r = GAP.kept(area::rect(from, 7, to - from, 5));
            assert_eq!((r.y, r.h), (7, 5));
            (r.x, r.x + r.w)
        };
        assert_eq!(kept(2, 9), (2, 4));
        assert_eq!(kept(6, 18), (14, 18));
        assert_eq!(kept(2, 18), (2, 18));
        assert_eq!(kept(6, 9), (14, 4), "nothing of it");
    }

    #[test]
    fn both_parts_go_over_into_the_ground_between_them() {
        let film = Canvas {
            w: 20,
            h: 2,
            bgra: [200, 200, 200, 255].repeat(40),
        };
        let on = Rgba::parse("#000000").expect("a colour");
        let got = GAP.join(&film, area::rect(0, 0, 20, 2), (on, 2.0));
        assert_eq!((got.w, got.h, got.bgra.len()), (13, 2, 13 * 2 * PIXEL));
        let (dots, _) = got.bgra.as_chunks::<PIXEL>();
        let blue: Vec<u8> = dots.iter().take(13).map(|p| p[0]).collect();
        assert_eq!(
            blue,
            [200, 200, 150, 50, 0, 0, 0, 50, 150, 200, 200, 200, 200]
        );
        let sharp = Gap {
            fade: Some(1),
            ..GAP
        };
        let got = sharp.join(&film, area::rect(0, 0, 20, 2), (on, 2.0));
        let near = [3, 7, 8].map(|x| got.bgra[x * PIXEL]);
        assert_eq!(near, [100, 100, 200], "over as many as its own number says");
    }

    #[test]
    fn soft_edges_go_over_into_the_ground_on_every_side_and_leave_the_middle() {
        let c = Canvas {
            w: 7,
            h: 6,
            bgra: [200, 200, 200, 255].repeat(42),
        };
        let got = softened(&c, Rgba::parse("#000000").expect("a colour"), 2.0);
        assert_eq!((got.w, got.h), (7, 6));
        let row = |y: i32| -> Vec<u8> {
            let at = |x| got.index(x, y).expect("inside");
            (0..7).map(|x| got.bgra[at(x)]).collect()
        };
        assert_eq!(row(2), [50, 150, 200, 200, 200, 150, 50]);
        assert_eq!((row(0)[3], row(1)[3], row(5)[3]), (50, 150, 50));
        assert!(row(0)[0] < 50, "a corner fades both ways");
    }

    #[test]
    fn a_word_is_whole_left_out_or_torn() {
        let word = |from: i32, to: i32| area::rect(from, 7, to - from, 5);
        let of = |r: Rect| (GAP.drops(r), GAP.tears(r, 2));
        assert_eq!(of(word(0, 2)), (false, false));
        assert_eq!(of(word(0, 3)), (false, true), "its end fades");
        assert_eq!(of(word(3, 15)), (false, true));
        assert_eq!(of(word(4, 14)), (true, true));
        assert_eq!(of(word(15, 20)), (false, true), "its start fades");
        assert_eq!(of(word(16, 20)), (false, false));
    }

    #[test]
    fn parts_one_under_the_other_go_by_the_same_rules_from_the_upper_edge() {
        let under = Gap { down: true, ..GAP };
        let (tall, wide) = (area::rect(7, 2, 5, 16), area::rect(2, 7, 16, 5));
        let turn = |r: Rect| area::rect(r.y, r.x, r.h, r.w);
        assert_eq!(under.mark(tall), GAP.mark(wide).map(turn));
        assert_eq!(under.kept(tall), turn(GAP.kept(wide)));
        // Each pixel of one colour of its own.
        let bgra = (0..120).flat_map(|n| [n, 0, 0, 255]).collect();
        let film = Canvas { w: 6, h: 20, bgra };
        let on = (Rgba::parse("#000000").expect("a colour"), 0.5);
        let got = under.join(&film, area::rect(1, 0, 2, 20), on);
        assert_eq!((got.w, got.h), (2, 13));
        let blue = |x: usize, y: usize| got.bgra[(y * 2 + x) * PIXEL];
        assert_eq!([blue(0, 0), blue(1, 0), blue(0, 1)], [1, 2, 7]);
        assert_eq!([blue(0, 5), blue(0, 8), blue(1, 12)], [0, 91, 116]);
    }
}
