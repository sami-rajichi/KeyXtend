//! The colours of a picture as a palette of at most 256, when no colour moves farther than one can see. The most used
//! colour of each group stays exact, so the paper of the picture is the paper of the page.

use std::collections::BTreeMap;

use super::paint::{Canvas, PIXEL};
use super::table;

/// Red, green and blue.
pub type Colour = [u8; 3];

/// A picture's colours and which of them each pixel has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indexed {
    /// The palette.
    pub colours: Vec<Colour>,
    /// Each pixel's place in it, row by row.
    pub pixels: Vec<u8>,
}

/// The colour of a canvas's pixel.
pub fn colour(p: [u8; PIXEL]) -> Colour {
    [p[2], p[1], p[0]]
}

/// Colours close to each other, and how often each is used.
#[derive(Debug, Clone)]
struct Group(Vec<(Colour, usize)>);

impl Group {
    /// The channel in which its colours lie farthest apart, and how far.
    fn widest(&self) -> (usize, u8) {
        let reach = |n: usize| {
            let values = || self.0.iter().map(|(c, _)| c[n]);
            values().max().unwrap_or(0) - values().min().unwrap_or(0)
        };
        let all = (0..3).map(|n| (n, reach(n)));
        all.max_by_key(|(_, far)| *far).unwrap_or((0, 0))
    }

    /// The colour that stands for it: its most used one, else the middle when that lies nearer to all.
    fn stands(&self, off_by: u8) -> Colour {
        let most = self
            .0
            .iter()
            .max_by_key(|(_, n)| *n)
            .map_or([0; 3], |(c, _)| *c);
        if self.farthest(most) <= off_by {
            return most;
        }
        [0, 1, 2].map(|n| {
            let values = || self.0.iter().map(|(c, _)| c[n]);
            values()
                .min()
                .unwrap_or(0)
                .midpoint(values().max().unwrap_or(0))
        })
    }

    /// How far any of its colours is from `c` in any channel.
    fn farthest(&self, c: Colour) -> u8 {
        let off = |(o, _): &(Colour, usize)| (0..3).map(|n| o[n].abs_diff(c[n])).max();
        self.0.iter().filter_map(off).max().unwrap_or(0)
    }

    /// Both halves, cut at the middle of its widest channel.
    fn halves(self) -> (Self, Self) {
        let (n, _) = self.widest();
        let values = || self.0.iter().map(|(c, _)| c[n]);
        let middle = values()
            .min()
            .unwrap_or(0)
            .midpoint(values().max().unwrap_or(0));
        let (low, high) = self.0.into_iter().partition(|(c, _)| c[n] <= middle);
        (Self(low), Self(high))
    }
}

/// `c` with a palette as `rule` allows; none when it would need more colours or move one too far.
pub fn indexed(c: &Canvas, rule: &table::Palette) -> Option<Indexed> {
    let mut used: BTreeMap<Colour, usize> = BTreeMap::new();
    for p in c.bgra.as_chunks::<PIXEL>().0 {
        *used.entry(colour(*p)).or_default() += 1;
    }
    let mut groups = vec![Group(used.into_iter().collect())];
    while groups.len() < rule.most {
        let far = groups.iter().enumerate().max_by_key(|(_, g)| g.widest().1);
        let Some((n, _)) = far.filter(|(_, g)| g.widest().1 > 0) else {
            break;
        };
        let (low, high) = groups.swap_remove(n).halves();
        groups.extend([low, high]);
    }
    let colours: Vec<Colour> = groups.iter().map(|g| g.stands(rule.off_by)).collect();
    let near = groups
        .iter()
        .zip(&colours)
        .all(|(g, c)| g.farthest(*c) <= rule.off_by);
    if !near {
        return None;
    }
    let mut place = BTreeMap::new();
    for (n, g) in groups.iter().enumerate() {
        let n = u8::try_from(n).ok()?;
        place.extend(g.0.iter().map(|(c, _)| (*c, n)));
    }
    let pixels = c
        .bgra
        .as_chunks::<PIXEL>()
        .0
        .iter()
        .map(|p| place.get(&colour(*p)).copied());
    Some(Indexed {
        colours,
        pixels: pixels.collect::<Option<_>>()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: table::Palette = table::Palette { most: 4, off_by: 6 };

    /// A canvas one pixel high of `greys`.
    fn greys(greys: &[u8]) -> Canvas {
        let bgra = greys.iter().flat_map(|v| [*v, *v, *v, 255]).collect();
        Canvas {
            w: i32::try_from(greys.len()).expect("a width"),
            h: 1,
            bgra,
        }
    }

    /// The greys a picture shows once it went through a palette.
    fn back(i: &Indexed) -> Vec<u8> {
        i.pixels
            .iter()
            .map(|n| i.colours[usize::from(*n)][0])
            .collect()
    }

    #[test]
    fn few_colours_stay_exact() {
        let c = greys(&[0, 9, 200, 9, 255]);
        let got = indexed(&c, &RULE).expect("a palette");
        assert_eq!(
            (got.colours.len(), back(&got)),
            (4, vec![0, 9, 200, 9, 255])
        );
    }

    #[test]
    fn close_colours_share_one_and_the_most_used_stays_exact() {
        let c = greys(&[245, 245, 245, 244, 243, 27, 28, 120, 200]);
        let got = back(&indexed(&c, &RULE).expect("a palette"));
        assert_eq!(&got[..3], [245, 245, 245], "the paper is the page's");
        let off = got
            .iter()
            .zip([245, 245, 245, 244, 243, 27, 28, 120, 200u8]);
        assert!(off.into_iter().all(|(a, b)| a.abs_diff(b) <= 6), "{got:?}");
    }

    #[test]
    fn a_picture_whose_colours_would_move_too_far_keeps_them_all() {
        let c = greys(&[0, 40, 80, 120, 160, 200, 240]);
        assert_eq!(indexed(&c, &RULE), None);
        let wide = table::Palette { most: 8, ..RULE };
        assert!(indexed(&c, &wide).is_some());
    }
}
