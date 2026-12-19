//! The picture of the whole desktop the portal gives, as the bitmap our worker makes of it, cut into one shot for each
//! screen. The portal may draw it larger than X11's desktop, as on a scaled screen, so a pixel may average several.

use kx_module_api::ports::{BGRX_BYTES, Rect, Shot};
use std::ops::Range;

/// The size of the worker's bitmap header (`BITMAPINFOHEADER`), and where its width, height and depth lie.
const HEADER: usize = 40;
const WIDTH: usize = 4;
const HEIGHT: usize = 8;
const BITS: usize = 14;
/// The only depth the worker makes: blue, green, red and alpha.
const DEPTH: u16 = 32;

/// The desktop's picture: its size and its pixels, rows from the bottom up.
pub(super) struct Sheet<'a> {
    wide: usize,
    tall: usize,
    rows: &'a [u8],
}

impl<'a> Sheet<'a> {
    /// The bitmap `dib`; `None` for any other header or length than the worker makes.
    pub(super) fn read(dib: &'a [u8]) -> Option<Self> {
        let side = |at| usize::try_from(i32::from_le_bytes(field(dib, at)?)).ok();
        let header = usize::try_from(u32::from_le_bytes(field(dib, 0)?)).ok()?;
        let (wide, tall) = (side(WIDTH)?, side(HEIGHT)?);
        let rows = dib.get(HEADER..)?;
        let len = wide.checked_mul(tall)?.checked_mul(BGRX_BYTES)?;
        let ours = header == HEADER && u16::from_le_bytes(field(dib, BITS)?) == DEPTH;
        (ours && len > 0 && rows.len() == len).then_some(Self { wide, tall, rows })
    }

    /// Screen `part` of a desktop `whole` pixels wide and tall, which this picture shows all of; `None` when the part
    /// does not lie in it.
    pub(super) fn cut(&self, whole: (i32, i32), part: Rect) -> Option<Shot> {
        let size = |n: i32| usize::try_from(n).ok();
        let (wide, tall) = (size(whole.0)?, size(whole.1)?);
        let (x, y, w, h) = (size(part.x)?, size(part.y)?, size(part.w)?, size(part.h)?);
        if x + w > wide || y + h > tall || w == 0 {
            return None;
        }
        let across: Vec<_> = (x..x + w).map(|at| span(at, wide, self.wide)).collect();
        let plain = (wide, tall) == (self.wide, self.tall);
        let fill = |out: &mut [u8]| {
            for (at, line) in (y..).zip(out.chunks_exact_mut(w * BGRX_BYTES)) {
                if plain {
                    line.copy_from_slice(self.run(at, &(x..x + w)));
                } else {
                    self.line(&across, &span(at, tall, self.tall), line);
                }
            }
            true
        };
        Shot::filled(u32::try_from(w).ok()?, u32::try_from(h).ok()?, fill)
    }

    /// The bytes of columns `over` in row `y` from the top, both inside the picture.
    fn run(&self, y: usize, over: &Range<usize>) -> &[u8] {
        let row = (self.tall - 1 - y) * self.wide;
        &self.rows[(row + over.start) * BGRX_BYTES..(row + over.end) * BGRX_BYTES]
    }

    /// Writes a row of the shot to `line`: each pixel the mean of its `across` by `down` pixels here.
    fn line(&self, across: &[Range<usize>], down: &Range<usize>, line: &mut [u8]) {
        for (to, over) in line.as_chunks_mut::<BGRX_BYTES>().0.iter_mut().zip(across) {
            *to = self.mean(over, down.clone());
        }
    }

    /// The mean of the pixels in columns `over` and rows `down`.
    fn mean(&self, over: &Range<usize>, down: Range<usize>) -> [u8; BGRX_BYTES] {
        let pixels = down.flat_map(|y| self.run(y, over).as_chunks::<BGRX_BYTES>().0);
        let (mut sum, mut count) = ([0_u32; BGRX_BYTES], 0_u32);
        for pixel in pixels {
            for (total, part) in sum.iter_mut().zip(pixel) {
                *total += u32::from(*part);
            }
            count += 1;
        }
        sum.map(|total| u8::try_from(total / count.max(1)).unwrap_or(u8::MAX))
    }
}

/// The pixels of a picture `here` wide that show pixel `at` of a desktop `there` wide; one at least.
fn span(at: usize, there: usize, here: usize) -> Range<usize> {
    let start = (at * here / there).min(here.saturating_sub(1));
    let end = ((at + 1) * here / there).clamp(start + 1, here.max(start + 1));
    start..end
}

/// The field of `N` bytes at `at`.
fn field<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at + N)?.try_into().ok()
}
