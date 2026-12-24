//! Windows' `.ico` file: a list of pictures, the small ones as 32-bit bitmaps and the large ones as PNG.
//!
//! Every Windows program and resource tool reads the bitmaps; PNG keeps the 256 px picture small, as Windows' own icons
//! hold it.

use super::frame::{CHANNELS, Frame, PNG_MAGIC};

/// The file's reserved word and its type, an icon.
const HEAD: [u8; 4] = [0, 0, 1, 0];
/// Bytes of the file's head, with its count, and of one picture's entry after it.
const HEAD_LEN: usize = 6;
const ENTRY_LEN: usize = 16;
/// Colour planes and bits per pixel, as an entry and a bitmap's head both hold them.
const DEPTH: [u8; 4] = [1, 0, 32, 0];
/// Bytes of a bitmap's head (`BITMAPINFOHEADER`).
const INFO_LEN: u32 = 40;
/// Bits of the mask's row are padded to this many.
const MASK_ALIGN: usize = 32;
/// The most pixels an icon's picture may have.
const MOST: u16 = 256;

/// The icon file of `frames`, with those of `png_from` pixels and more as PNG.
pub(super) fn write(frames: &[Frame], png_from: u16) -> Result<Vec<u8>, String> {
    let count = u16::try_from(frames.len()).map_err(|e| e.to_string())?;
    let mut out = [HEAD.as_slice(), &count.to_le_bytes()].concat();
    let mut pictures = Vec::new();
    let start = HEAD_LEN + ENTRY_LEN * frames.len();
    for frame in frames {
        let picture = if frame.px >= png_from {
            frame.to_png()?
        } else {
            bitmap(frame)
        };
        out.extend(entry(frame.px, picture.len(), start + pictures.len())?);
        pictures.extend(picture);
    }
    out.extend(pictures);
    Ok(out)
}

/// The head's entry for a picture of `px` pixels, whose `len` bytes start at `at`.
fn entry(px: u16, len: usize, at: usize) -> Result<Vec<u8>, String> {
    let side = side(px).ok_or(format!("an icon holds up to {MOST} pixels"))?;
    Ok([[side, side, 0, 0], DEPTH, le(len)?, le(at)?].concat())
}

/// The one byte that holds a picture's size, where 0 stands for `MOST`; `None` for a size no icon has.
fn side(px: u16) -> Option<u8> {
    let held = (1..=MOST).contains(&px);
    held.then(|| u8::try_from(px % MOST).ok()).flatten()
}

/// `n` as the format's 32-bit numbers.
fn le(n: usize) -> Result<[u8; 4], String> {
    let n = u32::try_from(n).map_err(|e| e.to_string())?;
    Ok(n.to_le_bytes())
}

/// `frame` as an icon's bitmap: its head, whose height counts the mask too, its rows from the bottom, then the mask.
fn bitmap(frame: &Frame) -> Vec<u8> {
    let px = u32::from(frame.px);
    let mut out = Vec::new();
    for n in [INFO_LEN, px, px * 2] {
        out.extend(n.to_le_bytes());
    }
    out.extend(DEPTH);
    out.resize(INFO_LEN as usize, 0);
    let side = usize::from(frame.px);
    for row in frame.rgba.chunks(side * CHANNELS).rev() {
        let (pixels, _) = row.as_chunks::<CHANNELS>();
        out.extend(pixels.iter().flat_map(|[r, g, b, a]| [*b, *g, *r, *a]));
    }
    for row in frame.rgba.chunks(side * CHANNELS).rev() {
        out.extend(mask_row(row));
    }
    out
}

/// One row of the mask, a bit for each clear pixel, which programs that know no alpha leave undrawn.
fn mask_row(row: &[u8]) -> Vec<u8> {
    let (pixels, _) = row.as_chunks::<CHANNELS>();
    let mut bits = vec![0; mask_len(pixels.len())];
    for (x, [.., alpha]) in pixels.iter().enumerate() {
        if let (0, Some(byte)) = (alpha, bits.get_mut(x / 8)) {
            *byte |= 0x80 >> (x % 8);
        }
    }
    bits
}

/// Bytes of a mask row of `side` pixels.
fn mask_len(side: usize) -> usize {
    side.div_ceil(MASK_ALIGN) * MASK_ALIGN / 8
}

/// The pictures in icon file `bytes`, in order; `None` when it is not as `write` makes one with the same `png_from`.
pub(super) fn read(bytes: &[u8], png_from: u16) -> Option<Vec<Frame>> {
    let (head, rest) = bytes.split_at_checked(HEAD_LEN)?;
    let count = head.strip_prefix(&HEAD)?;
    let count = usize::from(u16::from_le_bytes(count.try_into().ok()?));
    let (entries, mut pictures) = rest.split_at_checked(count * ENTRY_LEN)?;
    let mut frames = Vec::new();
    for entry in entries.chunks(ENTRY_LEN) {
        let len = entry.get(8..12)?.try_into().ok()?;
        let len = usize::try_from(u32::from_le_bytes(len)).ok()?;
        let at = bytes.len() - pictures.len();
        let (body, rest) = pictures.split_at_checked(len)?;
        let frame = picture(body)?;
        let formed = body.starts_with(PNG_MAGIC) == (frame.px >= png_from);
        if !formed || entry != self::entry(frame.px, len, at).ok()? {
            return None;
        }
        frames.push(frame);
        pictures = rest;
    }
    pictures.is_empty().then_some(frames)
}

/// The picture in `bytes`, a PNG or an icon's bitmap.
fn picture(bytes: &[u8]) -> Option<Frame> {
    if bytes.starts_with(PNG_MAGIC) {
        return Frame::from_png(bytes);
    }
    let (head, rest) = bytes.split_at_checked(INFO_LEN as usize)?;
    let px = u32::from_le_bytes(head.get(4..8)?.try_into().ok()?);
    let px = u16::try_from(px).ok().filter(|px| *px > 0)?;
    let side = usize::from(px);
    let colours = rest.get(..side * side * CHANNELS)?;
    let rows = colours.chunks(side * CHANNELS).rev();
    let rgba = rows.flat_map(|row| {
        let (pixels, _) = row.as_chunks::<CHANNELS>();
        pixels.iter().flat_map(|[b, g, r, a]| [*r, *g, *b, *a])
    });
    let frame = Frame::new(px, rgba.collect())?;
    // The head and the mask follow from the colours, so a file with others is not ours.
    (bitmap(&frame) == bytes).then_some(frame)
}

#[cfg(test)]
mod tests;
