//! The pointer in the picture. A copy of the screen never holds it, as the graphics card lays it on last, so it is laid
//! in afterwards: the system's own arrow or thin text pointer, where it was, as large as the app is drawn.

use kx_module_api::ports::{Point, Rect};
use kx_theme::Rgba;
use kx_theme::contrast::contrast;

use super::area::{self, len};
use super::paint::{Canvas, PIXEL};

pub mod live;

/// Which pointer Windows shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// The arrow.
    Arrow,
    /// The thin one over text.
    Beam,
    /// Another one.
    Other,
}

/// A pointer's picture, as it shows over black and over white: between both each colour of the screen under it goes one
/// even way, also where the pointer turns it round, as the thin one does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprite {
    /// Its width and height in pixels.
    size: (i32, i32),
    /// Its tip, from its corner.
    pub tip: Point,
    /// Its pixels over black and over white: blue, green, red and nothing.
    both: Vec<[[u8; PIXEL]; 2]>,
}

/// The pointers a picture may hold, both as large as the app is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprites {
    /// The arrow.
    pub arrow: Sprite,
    /// The thin one.
    pub beam: Sprite,
}

impl Sprites {
    /// The thin one when `beam`, else the arrow.
    pub fn of(&self, beam: bool) -> &Sprite {
        if beam { &self.beam } else { &self.arrow }
    }
}

/// A channel as it shows over `under`, being `b` over black and `w` over white.
fn mixed(b: u8, w: u8, under: u8) -> u8 {
    let [b, w, under, full] = [b, w, under, u8::MAX].map(i32::from);
    let round = if w >= b { full / 2 } else { -full / 2 };
    u8::try_from(b + ((w - b) * under + round) / full).unwrap_or(u8::MAX)
}

impl Sprite {
    /// The pointer that shows as `on_black` over black and as `on_white` over white, `size` large with its tip at `tip`.
    pub fn between(on_black: &[u8], on_white: &[u8], size: (i32, i32), tip: Point) -> Self {
        let [black, white] = [on_black, on_white].map(|p| p.as_chunks::<PIXEL>().0);
        let both = black.iter().zip(white).map(|(b, w)| [*b, *w]);
        Self {
            size,
            tip,
            both: both.collect(),
        }
    }

    /// Each pixel that does not just let the screen through: its place from the tip and its number.
    fn solid(&self) -> impl Iterator<Item = (Point, usize)> + '_ {
        let clear = |[b, w]: &[[u8; PIXEL]; 2]| (0..3).all(|n| b[n] == 0 && w[n] == u8::MAX);
        let wide = len(self.size.0).max(1);
        let there = self.both.iter().enumerate().filter(move |(_, p)| !clear(p));
        there.map(move |(n, _)| {
            let (x, y) = (area::coord(n % wide), area::coord(n / wide));
            let at = Point {
                x: x - self.tip.x,
                y: y - self.tip.y,
            };
            (at, n)
        })
    }

    /// Some of it shows.
    pub fn shows(&self) -> bool {
        self.solid().next().is_some()
    }

    /// The box around all that shows of it with its tip at `at`.
    pub fn cover(&self, at: Point) -> Rect {
        let each = self.solid();
        let each = each.map(|(p, _)| area::rect(at.x + p.x, at.y + p.y, 1, 1));
        each.reduce(area::union).unwrap_or_default()
    }

    /// Lays it on `c` with its tip at `at`, from the canvas's corner.
    pub fn lay(&self, c: &mut Canvas, at: Point) {
        for (p, n) in self.solid() {
            let Some(i) = c.index(at.x + p.x, at.y + p.y) else {
                continue;
            };
            let [b, w] = &self.both[n];
            for (k, under) in c.bgra[i..i + 3].iter_mut().enumerate() {
                *under = mixed(b[k], w[k], *under);
            }
        }
    }

    /// The contrast between its strongest half, with its tip at `at` on `c`, and what lies under that half: how clearly
    /// one sees it there.
    pub fn contrast(&self, c: &Canvas, at: Point) -> f32 {
        let seen = self.solid().filter_map(|(p, n)| {
            let i = c.index(at.x + p.x, at.y + p.y)?;
            let under = rgba(&c.bgra[i..i + 3]);
            let [b, w] = &self.both[n];
            let over = [0, 1, 2].map(|k| mixed(b[k], w[k], c.bgra[i + k]));
            Some(contrast(under, rgba(&over)))
        });
        let mut seen: Vec<f32> = seen.collect();
        seen.sort_by(|a, b| b.total_cmp(a));
        seen.truncate(seen.len().div_ceil(2));
        let count = f32::from(u16::try_from(seen.len()).unwrap_or(u16::MAX).max(1));
        seen.iter().sum::<f32>() / count
    }
}

/// The colour of a pixel's blue, green and red.
fn rgba(bgr: &[u8]) -> Rgba {
    Rgba {
        r: bgr[2],
        g: bgr[1],
        b: bgr[0],
        a: u8::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(v: u8) -> Rgba {
        Rgba {
            r: v,
            g: v,
            b: v,
            a: 255,
        }
    }

    /// A pointer of two pixels: a white one, then a black one that covers half.
    fn sprite() -> Sprite {
        let on_black = [255, 255, 255, 0, 0, 0, 0, 0];
        let on_white = [255, 255, 255, 0, 128, 128, 128, 0];
        Sprite::between(&on_black, &on_white, (2, 1), Point { x: 1, y: 0 })
    }

    /// A thin pointer that turns what lies under it round, between two pixels that let it through.
    fn turning() -> Sprite {
        let on_black = [[0; 4], [255; 4], [0; 4]].concat();
        let on_white = [[255; 4], [0; 4], [255; 4]].concat();
        Sprite::between(&on_black, &on_white, (3, 1), Point { x: 1, y: 0 })
    }

    /// The blue of each pixel of `c`.
    fn blue(c: &Canvas) -> Vec<u8> {
        c.bgra.as_chunks::<PIXEL>().0.iter().map(|p| p[0]).collect()
    }

    #[test]
    fn it_shows_and_covers_only_where_it_does_not_let_the_screen_through() {
        let at = Point { x: 10, y: 5 };
        assert_eq!(sprite().cover(at), area::rect(9, 5, 2, 1));
        assert_eq!(turning().cover(at), area::rect(10, 5, 1, 1));
        let none = Sprite::between(&[0; 4], &[255; 4], (1, 1), Point::default());
        assert!(!none.shows() && sprite().shows());
        assert_eq!(none.cover(at), Rect::default());
    }

    #[test]
    fn it_lies_with_its_tip_at_the_point_and_is_cut_at_the_edges() {
        let mut c = Canvas::new(3, 2, grey(100));
        sprite().lay(&mut c, Point { x: 2, y: 1 });
        assert_eq!(blue(&c), [100, 100, 100, 100, 255, 50]);
        let before = c.clone();
        sprite().lay(&mut c, Point { x: -5, y: 9 });
        assert_eq!(c, before, "nothing of it lies on the canvas");
    }

    #[test]
    fn a_pointer_that_turns_colours_round_does_so_over_any_ground() {
        for (under, over) in [(0, 255), (255, 0), (60, 195)] {
            let mut c = Canvas::new(3, 1, grey(under));
            turning().lay(&mut c, Point { x: 1, y: 0 });
            assert_eq!(blue(&c), [under, over, under]);
        }
    }

    #[test]
    fn its_contrast_says_how_clearly_one_sees_it() {
        let on = |v| Canvas::new(3, 1, grey(v));
        let at = Point { x: 1, y: 0 };
        assert!((turning().contrast(&on(255), at) - 21.0).abs() < 0.1);
        assert!(
            turning().contrast(&on(127), at) < 1.1,
            "over a middle grey it goes under"
        );
        let paper = Canvas::new(3, 1, Rgba::parse("#3B332A").expect("a colour"));
        assert!(turning().contrast(&paper, at) > 6.0);
    }
}
