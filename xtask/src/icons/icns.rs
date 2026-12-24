//! The Mac's `.icns` file: one picture for each size of Apple's iconset, plain and Retina, each under its own
//! four-letter name.
//!
//! The plain 16 and 32 point pictures are packed colour planes (macOS 11 on), as an app's icon with PNG there draws
//! scrambled; the others are PNG.

use super::frame::{CHANNELS, Frame};

/// What starts the file, before its length.
const MAGIC: [u8; 4] = *b"icns";
/// Bytes of the file's head and of each picture's: a name and a length that counts the head too.
const HEAD_LEN: usize = 8;
/// What starts a picture of packed planes.
const PLANES: &[u8; 4] = b"ARGB";
/// The planes' order, as places in a pixel's red, green, blue and alpha.
const ORDER: [usize; CHANNELS] = [3, 0, 1, 2];
/// Each picture's points, pixels to a point and name; those of `PACKED` names are planes.
const NAMES: [(u16, u16, [u8; 4]); 10] = [
    (16, 1, *b"ic04"),
    (16, 2, *b"ic11"),
    (32, 1, *b"ic05"),
    (32, 2, *b"ic12"),
    (128, 1, *b"ic07"),
    (128, 2, *b"ic13"),
    (256, 1, *b"ic08"),
    (256, 2, *b"ic14"),
    (512, 1, *b"ic09"),
    (512, 2, *b"ic10"),
];
/// The names whose pictures are packed planes.
const PACKED: [[u8; 4]; 2] = [*b"ic04", *b"ic05"];
/// A packed run's first byte: from this value up one byte repeats, under it plain bytes follow.
const REPEAT: usize = 0x80;
/// The fewest and most bytes one repeat stands for, and the most plain bytes after one first byte.
const RUN_MIN: usize = 3;
const RUN_MAX: usize = 130;
const PLAIN_MAX: usize = 128;

/// The pixels of each picture for the sizes in `points`, in the file's order; a size the format lacks is refused.
pub(super) fn pixels(points: &[u16]) -> Result<Vec<u16>, String> {
    let unnamed = |p: &&u16| !NAMES.iter().any(|(points, ..)| points == *p);
    if let Some(odd) = points.iter().find(unnamed) {
        return Err(format!("a Mac icon has no size of {odd} points"));
    }
    Ok(named(points).map(|(px, _)| px).collect())
}

/// The pixels and name of each picture for the sizes in `points`.
fn named(points: &[u16]) -> impl Iterator<Item = (u16, [u8; 4])> + '_ {
    let held = NAMES.iter().filter(|(p, ..)| points.contains(p));
    held.map(|(p, scale, name)| (p * scale, *name))
}

/// The icon file of `frames`, which are the pictures `pixels` names for `points`, in its order.
pub(super) fn write(points: &[u16], frames: &[Frame]) -> Result<Vec<u8>, String> {
    let (want, got) = (pixels(points)?, frames.iter().map(|f| f.px));
    if !got.eq(want.iter().copied()) {
        return Err(format!("a Mac icon needs pictures of {want:?} pixels"));
    }
    let mut body = Vec::new();
    for ((_, name), frame) in named(points).zip(frames) {
        let picture = if PACKED.contains(&name) {
            planes(frame)
        } else {
            frame.to_png()?
        };
        body.extend(block(name, &picture)?);
    }
    block(MAGIC, &body)
}

/// `body` under `name`, with the length of both and of itself.
fn block(name: [u8; 4], body: &[u8]) -> Result<Vec<u8>, String> {
    let len = u32::try_from(HEAD_LEN + body.len()).map_err(|e| e.to_string())?;
    Ok([name.as_slice(), &len.to_be_bytes(), body].concat())
}

/// `frame` as packed planes: every alpha value, then every red, green and blue one.
fn planes(frame: &Frame) -> Vec<u8> {
    let mut out = PLANES.to_vec();
    for at in ORDER {
        let plane: Vec<u8> = frame.pixels().map(|p| p[at]).collect();
        pack(&plane, &mut out);
    }
    out
}

/// Adds `plane` to `out`, its runs of one value shortened.
fn pack(plane: &[u8], out: &mut Vec<u8>) {
    let mut plain = Vec::new();
    let runs = plane.chunk_by(|a, b| a == b);
    for run in runs.flat_map(|same| same.chunks(RUN_MAX)) {
        match run {
            [value, ..] if run.len() >= RUN_MIN => {
                pack_plain(&mut plain, out);
                out.extend([byte(run.len() - RUN_MIN + REPEAT), *value]);
            }
            _ => plain.extend(run),
        }
    }
    pack_plain(&mut plain, out);
}

/// Moves `plain` to `out`, each part after its count.
fn pack_plain(plain: &mut Vec<u8>, out: &mut Vec<u8>) {
    for part in plain.chunks(PLAIN_MAX) {
        out.push(byte(part.len() - 1));
        out.extend(part);
    }
    plain.clear();
}

/// `n` as a run's first byte, which the run limits keep in range.
fn byte(n: usize) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// The pictures in icon file `bytes` for `points`, in order; `None` when it is not as `write` makes one.
pub(super) fn read(points: &[u16], bytes: &[u8]) -> Option<Vec<Frame>> {
    let (name, mut body, after) = unblock(bytes)?;
    if name != MAGIC || !after.is_empty() {
        return None;
    }
    let mut frames = Vec::new();
    for (px, name) in named(points) {
        let (held, picture, rest) = unblock(body)?;
        let frame = if PACKED.contains(&name) {
            unpack(px, picture.strip_prefix(PLANES)?)?
        } else {
            Frame::from_png(picture)?
        };
        if held != name || frame.px != px {
            return None;
        }
        frames.push(frame);
        body = rest;
    }
    body.is_empty().then_some(frames)
}

/// The name and body at the start of `bytes`, and what follows them.
fn unblock(bytes: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let (name, rest) = bytes.split_at_checked(4)?;
    let len = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?);
    let body = bytes.get(HEAD_LEN..usize::try_from(len).ok()?)?;
    Some((name, body, &bytes[HEAD_LEN + body.len()..]))
}

/// The picture of `px` pixels whose packed planes are `data`.
fn unpack(px: u16, mut data: &[u8]) -> Option<Frame> {
    let count = usize::from(px) * usize::from(px);
    let mut rgba = vec![0; count * CHANNELS];
    for at in ORDER {
        let (plane, rest) = unpack_plane(data, count)?;
        for (pixel, value) in rgba.chunks_mut(CHANNELS).zip(plane) {
            pixel[at] = value;
        }
        data = rest;
    }
    data.is_empty().then(|| Frame::new(px, rgba)).flatten()
}

/// One plane of `count` values from the start of `data`, and what follows it.
fn unpack_plane(mut data: &[u8], count: usize) -> Option<(Vec<u8>, &[u8])> {
    let mut plane = Vec::with_capacity(count);
    while plane.len() < count {
        let (first, rest) = data.split_first()?;
        let first = usize::from(*first);
        data = if let Some(more) = first.checked_sub(REPEAT) {
            let (value, rest) = rest.split_first()?;
            plane.resize(plane.len() + more + RUN_MIN, *value);
            rest
        } else {
            let (plain, rest) = rest.split_at_checked(first + 1)?;
            plane.extend(plain);
            rest
        };
    }
    (plane.len() == count).then_some((plane, data))
}

#[cfg(test)]
mod tests;
