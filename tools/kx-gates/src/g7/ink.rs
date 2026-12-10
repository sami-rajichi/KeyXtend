//! Where the typed text's ink sits in Settings' field (ADR-0020's "in place"): the columns whose pixels differ from
//! the field's background inside a border, with runs no wider than the caret left out.

use std::collections::HashMap;
use std::ops::Range;

use kx_module_api::ports::physical;

use crate::p13cfg::{G7, Side};

/// Why there are no gaps when the field shows no ink but the caret's.
pub const NO_INK: &str = "the field showed no text's ink, so G7 could not judge its place";
/// Why there are none when the border leaves nothing to read.
pub const NO_ROOM: &str = "the field's box is all border, so G7 could not judge its place";
/// Bytes per pixel in a picture: blue, green, red and one unused.
const BYTES: usize = 4;

/// A picture of the field: its size in pixels and its bytes, top row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    bgra: Vec<u8>,
}

impl Grid {
    /// A picture `width` by `height` of `bgra`, refused when the bytes do not fill it.
    pub fn new(width: usize, height: usize, bgra: Vec<u8>) -> Result<Self, String> {
        let bytes = width.checked_mul(height).and_then(|n| n.checked_mul(BYTES));
        if bytes != Some(bgra.len()) {
            return Err(format!(
                "the field's picture is not {width} by {height} pixels"
            ));
        }
        Ok(Self {
            width,
            height,
            bgra,
        })
    }

    /// The blue, green and red of the pixel at column `x`, row `y`.
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * BYTES;
        [self.bgra[i], self.bgra[i + 1], self.bgra[i + 2]]
    }
}

/// How the ink is read, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    /// The border left out on each side.
    pub inset: usize,
    /// The channel difference from the background that a pixel must pass to count as ink.
    pub diff: u8,
    /// The widest run of ink columns taken for the caret.
    pub caret: usize,
}

/// `[g7]`'s ink reading for a window drawn at `dpi`.
pub fn look(g: &G7, dpi: u32) -> Look {
    let px = |logical: u32| usize::try_from(physical(f64::from(logical), dpi).unsigned_abs());
    Look {
        inset: px(g.inset_px).unwrap_or(usize::MAX),
        diff: g.ink_diff,
        caret: px(g.caret_px).unwrap_or(usize::MAX),
    }
}

/// The ink's gaps to the field's `start` edge and to its other edge, in pixels inside the border.
pub fn gaps(grid: &Grid, look: Look, start: Side) -> Result<[usize; 2], String> {
    let (cols, rows) = inside(grid, look.inset).ok_or(NO_ROOM)?;
    let paper = background(grid, &cols, &rows);
    let differs = |c: [u8; 3]| c.iter().zip(paper).any(|(&a, b)| a.abs_diff(b) > look.diff);
    let column = |x: usize| rows.clone().any(|y| differs(grid.at(x, y)));
    let inked: Vec<bool> = cols.clone().map(column).collect();
    let [first, last] = extent(&inked, look.caret).ok_or(NO_INK)?;
    let [left, right] = [first, inked.len() - 1 - last];
    Ok(match start {
        Side::Left => [left, right],
        Side::Right => [right, left],
    })
}

/// True when the ink sits nearer the designed start edge than the other.
pub fn in_place([start, end]: [usize; 2]) -> bool {
    start < end
}

/// The columns and rows inside `inset` of each side, none when nothing is left.
fn inside(grid: &Grid, inset: usize) -> Option<(Range<usize>, Range<usize>)> {
    let cols = inset..grid.width.checked_sub(inset)?;
    let rows = inset..grid.height.checked_sub(inset)?;
    (!cols.is_empty() && !rows.is_empty()).then_some((cols, rows))
}

/// The field's background: the colour most pixels inside the border hold.
fn background(grid: &Grid, cols: &Range<usize>, rows: &Range<usize>) -> [u8; 3] {
    let mut seen: HashMap<[u8; 3], usize> = HashMap::new();
    for y in rows.clone() {
        for x in cols.clone() {
            *seen.entry(grid.at(x, y)).or_default() += 1;
        }
    }
    let most = seen.into_iter().max_by_key(|&(c, n)| (n, c));
    most.map(|(c, _)| c).unwrap_or_default()
}

/// The first and last inked column of the runs wider than `caret`, none when no run is.
fn extent(inked: &[bool], caret: usize) -> Option<[usize; 2]> {
    let (mut at, mut kept): (usize, Option<[usize; 2]>) = (0, None);
    for run in inked.chunk_by(|a, b| a == b) {
        if run[0] && run.len() > caret {
            let first = kept.map_or(at, |[f, _]| f);
            kept = Some([first, at + run.len() - 1]);
        }
        at += run.len();
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up field: its size, its background, its text and its border.
    const W: usize = 60;
    const H: usize = 12;
    const PAPER: [u8; 3] = [250, 250, 250];
    const INK: [u8; 3] = [20, 20, 20];
    const LINE: [u8; 3] = [120, 120, 120];
    /// The reading the tests use: a 1-pixel border, a clear difference, a 2-pixel caret.
    const LOOK: Look = Look {
        inset: 1,
        diff: 64,
        caret: 2,
    };

    /// Columns `x` drawn in a colour.
    type Mark = (Range<usize>, [u8; 3]);

    /// A field of `paper` with `marks`, each drawn over the rows inside the border.
    fn field(paper: [u8; 3], marks: &[Mark]) -> Grid {
        let mut px = vec![paper; W * H];
        for (xs, c) in marks {
            for y in 2..H - 2 {
                xs.clone().for_each(|x| px[y * W + x] = *c);
            }
        }
        let bytes = px.iter().flat_map(|&[b, g, r]| [b, g, r, 0]).collect();
        Grid::new(W, H, bytes).expect("fills")
    }

    /// The field with a border all round in `LINE`.
    fn bordered(marks: &[Mark]) -> Grid {
        let mut g = field(PAPER, marks);
        let edge = |x: usize, y: usize| x == 0 || y == 0 || x == W - 1 || y == H - 1;
        for i in (0..W * H).filter(|i| edge(i % W, i / W)) {
            g.bgra[i * BYTES..i * BYTES + 3].copy_from_slice(&LINE);
        }
        g
    }

    /// The gaps `LOOK` reads in `g` from edge `start`.
    fn read(g: &Grid, start: Side) -> Result<[usize; 2], String> {
        gaps(g, LOOK, start)
    }

    #[test]
    fn text_against_the_designed_edge_is_in_place_and_against_the_other_is_not() {
        let left = field(PAPER, &[(3..20, INK)]);
        let got = read(&left, Side::Left).expect("ink");
        assert_eq!(got, [2, W - 1 - 20]);
        assert!(in_place(got));
        let flipped = read(&left, Side::Right).expect("ink");
        assert_eq!(flipped, [W - 1 - 20, 2]);
        assert!(!in_place(flipped), "a mirrored field fails");
    }

    #[test]
    fn light_text_on_a_dark_field_reads_the_same() {
        let dark = field(INK, &[(W - 15..W - 4, PAPER)]);
        assert!(!in_place(read(&dark, Side::Left).expect("ink")));
        assert!(in_place(read(&dark, Side::Right).expect("ink")));
    }

    #[test]
    fn a_field_with_no_ink_says_so() {
        let no_ink = Err(NO_INK.to_string());
        assert_eq!(read(&field(PAPER, &[]), Side::Left), no_ink);
        let faint = [PAPER[0] - LOOK.diff; 3];
        assert_eq!(read(&field(PAPER, &[(3..20, faint)]), Side::Left), no_ink);
    }

    #[test]
    fn a_border_or_the_caret_alone_is_no_ink() {
        let no_ink = Err(NO_INK.to_string());
        assert_eq!(read(&bordered(&[]), Side::Left), no_ink);
        let caret = || (W - 3..W - 1, INK);
        assert_eq!(read(&bordered(&[caret()]), Side::Left), no_ink);
        let text = bordered(&[(4..18, INK), caret()]);
        let got = read(&text, Side::Left);
        assert_eq!(got, Ok([3, W - 1 - 18]), "the caret stretches nothing");
    }

    #[test]
    fn a_box_no_wider_than_its_border_or_a_short_picture_is_refused() {
        let thin = Look {
            inset: W / 2,
            ..LOOK
        };
        let got = gaps(&field(PAPER, &[(3..20, INK)]), thin, Side::Left);
        assert_eq!(got, Err(NO_ROOM.into()));
        assert!(Grid::new(W, H, vec![0; W * H]).is_err());
        assert!(Grid::new(usize::MAX, 2, Vec::new()).is_err());
    }
}
