//! A film of one box of the screen: a first picture, then each change with the time the screen showed it. Nothing is
//! lost and little memory is needed, as only the changed part of a picture is kept.

use kx_module_api::ports::{Point, Rect};

use super::area::{self, len};
use super::paint::{Canvas, PIXEL};

mod diff;
mod looks;
pub mod roll;

pub use diff::{changed, piece};
use diff::{changed_in, lay};
use looks::Looks;

/// Bytes in a megabyte.
const MB: u64 = 1024 * 1024;

/// One copy of the box as an eye saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy {
    /// When the screen showed it, in µs of Windows' own counter.
    pub at_us: i64,
    /// Its pixels.
    pub bgra: Vec<u8>,
    /// Pictures of the screen that went by unseen before it; none when nobody can say.
    pub lost: Option<u32>,
    /// Where the pointer was, while it showed.
    pub pointer: Option<Point>,
}

/// One change of the box.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    at_us: i64,
    /// The part that changed, from the box's corner; empty when only the pointer moved.
    part: Rect,
    bgra: Vec<u8>,
    pointer: Option<Point>,
}

/// The film.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Film {
    /// The box on the screen.
    pub area: Rect,
    /// Every look at the screen, also those that saw nothing new.
    looks: Looks,
    /// The latest picture whole, to find the next change.
    now: Vec<u8>,
    changes: Vec<Change>,
    held: u64,
    max: u64,
}

impl Film {
    /// An empty film of `area` that may take `max_mb` megabytes.
    pub fn new(area: Rect, max_mb: u64) -> Self {
        Self {
            area,
            looks: Looks::default(),
            now: Vec::new(),
            changes: Vec::new(),
            held: 0,
            max: max_mb.saturating_mul(MB),
        }
    }

    /// A film without a picture, for a rehearsal: only where the pointer was, from each time on.
    pub fn unseen(area: Rect, ways: &[(i64, Point)]) -> Self {
        let mut film = Self::new(area, 0);
        for (at_us, pointer) in ways {
            film.looks.add(*at_us, Some(0));
            film.changes.push(Change {
                at_us: *at_us,
                part: Rect::default(),
                bgra: Vec::new(),
                pointer: Some(*pointer),
            });
        }
        film.rest(i64::MAX);
        film
    }

    /// Adds `copy`: whether anything changed since the last one.
    pub fn add(&mut self, copy: Copy) -> Result<bool, String> {
        let size = len(self.area.w) * len(self.area.h) * PIXEL;
        if copy.bgra.len() != size {
            return Err("a copy of the screen is not as large as its box".into());
        }
        let at_us = self.looks.add(copy.at_us, copy.lost);
        let part = if self.changes.is_empty() {
            area::rect(0, 0, self.area.w, self.area.h)
        } else {
            changed(&self.now, &copy.bgra, self.area.w)
        };
        let moved = self
            .changes
            .last()
            .is_none_or(|c| c.pointer != copy.pointer);
        if part.w == 0 && !moved {
            return Ok(false);
        }
        let bgra = piece(&copy.bgra, self.area.w, part);
        self.held = self
            .held
            .saturating_add(u64::try_from(bgra.len()).unwrap_or(u64::MAX));
        if self.held > self.max {
            return Err(format!(
                "the film takes more than {} MB: raise [shots.film] max_mb or make its box smaller",
                self.max / MB
            ));
        }
        self.changes.push(Change {
            at_us,
            part,
            bgra,
            pointer: copy.pointer,
        });
        self.now = copy.bgra;
        Ok(true)
    }

    /// Notes that the screen showed nothing new up to `at_us`.
    pub fn rest(&mut self, at_us: i64) {
        self.looks.rest(at_us);
    }

    /// Every look at the screen.
    pub fn looks(&self) -> &Looks {
        &self.looks
    }

    /// How many pictures it holds.
    pub fn count(&self) -> usize {
        self.changes.len()
    }

    /// When picture `n` showed.
    pub fn at_us(&self, n: usize) -> Option<i64> {
        self.changes.get(n).map(|c| c.at_us)
    }

    /// Where the pointer was in picture `n`, on the screen.
    pub fn pointer(&self, n: usize) -> Option<Point> {
        self.changes.get(n).and_then(|c| c.pointer)
    }

    /// The picture that the screen showed at `at_us`; the first when it began later, none when there is none.
    pub fn showing(&self, at_us: i64) -> Option<usize> {
        let after = self.changes.partition_point(|c| c.at_us <= at_us);
        (!self.changes.is_empty()).then(|| after.saturating_sub(1))
    }

    /// The canvas its pictures are laid on, one after the other.
    fn blank(&self) -> Canvas {
        Canvas {
            w: self.area.w,
            h: self.area.h,
            bgra: vec![0; len(self.area.w) * len(self.area.h) * PIXEL],
        }
    }

    /// The pictures from `from` on, each whole, in order.
    pub fn play(&self, from: usize) -> impl Iterator<Item = (i64, Canvas)> + '_ {
        let mut on = self.blank();
        let whole = self.changes.iter().enumerate().map(move |(n, c)| {
            lay(&mut on, c.part, &c.bgra);
            (n >= from).then(|| (c.at_us, on.clone()))
        });
        whole.flatten()
    }

    /// Picture `n`, whole.
    pub fn picture(&self, n: usize) -> Option<Canvas> {
        self.play(n).next().map(|(_, c)| c)
    }

    /// Each picture after number `from` with the box, on the screen, around all that changed in `within` since then;
    /// empty while nothing did.
    pub fn drawn(&self, within: Rect, from: usize) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let inside = area::meet(within, self.area).unwrap_or_default();
        let part = area::within(inside, self.area);
        let (mut on, mut all) = (self.blank(), Rect::default());
        let pictures = self.changes.iter().enumerate().map(move |(n, c)| {
            if n > from {
                let more = changed_in(&mut on, c.part, &c.bgra, part);
                if more.w > 0 {
                    let more = area::moved(more, inside.x, inside.y);
                    all = if all.w > 0 {
                        area::union(all, more)
                    } else {
                        more
                    };
                }
            } else {
                lay(&mut on, c.part, &c.bgra);
            }
            (n, all)
        });
        pictures.skip(from.saturating_add(1))
    }
}

#[cfg(test)]
pub mod tests;
