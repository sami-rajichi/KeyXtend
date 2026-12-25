//! The files: a cut picture as a plain PNG with nothing in it but its pixels, and a film as an animated PNG, in which
//! each picture keeps its own time and only what changed is stored.

use std::io::Cursor;

use kx_module_api::ports::Rect;
use png::{
    BitDepth, BlendOp, ColorType, Compression, Decoder, DecodingError, DisposeOp, Encoder,
    EncodingError,
};

use super::area::len;
use super::colours::{colour, indexed};
use super::film::{changed, piece};
use super::paint::{Canvas, PIXEL};
use super::table::Palette;

/// Parts of a second in which a film's times are written.
const PER_S: u16 = 10_000;
/// Microseconds in one such part.
const US_PER: i64 = 100;

/// `e` in words.
#[allow(clippy::needless_pass_by_value, reason = "It fits `map_err` as it is.")]
fn fail(e: EncodingError) -> String {
    format!("the PNG did not write: {e}")
}

/// A side of a picture as a PNG takes it.
fn side(v: i32) -> u32 {
    u32::try_from(v).unwrap_or(0)
}

/// The colours of `bgra`, three bytes a pixel.
fn rgb(bgra: &[u8]) -> Vec<u8> {
    bgra.as_chunks::<PIXEL>()
        .0
        .iter()
        .copied()
        .flat_map(colour)
        .collect()
}

/// `c` as a PNG with a palette when `rule` allows, else with all its colours, and with nothing else in it.
pub fn picture(c: &Canvas, rule: &Palette) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut e = Encoder::new(&mut out, side(c.w), side(c.h));
    e.set_depth(BitDepth::Eight);
    let data = if let Some(i) = indexed(c, rule) {
        e.set_color(ColorType::Indexed);
        e.set_palette(i.colours.concat());
        i.pixels
    } else {
        e.set_color(ColorType::Rgb);
        rgb(&c.bgra)
    };
    e.set_compression(Compression::High);
    let mut w = e.write_header().map_err(fail)?;
    w.write_image_data(&data).map_err(fail)?;
    w.finish().map_err(fail)?;
    Ok(out)
}

/// `c` as a PNG with all its colours.
pub fn whole(c: &Canvas) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut e = Encoder::new(&mut out, side(c.w), side(c.h));
    e.set_depth(BitDepth::Eight);
    e.set_color(ColorType::Rgb);
    e.set_compression(Compression::High);
    let mut w = e.write_header().map_err(fail)?;
    w.write_image_data(&rgb(&c.bgra)).map_err(fail)?;
    w.finish().map_err(fail)?;
    Ok(out)
}

/// The picture that `whole` made `bytes` of.
pub fn read(bytes: &[u8]) -> Result<Canvas, String> {
    let no = |e: DecodingError| format!("the PNG did not read: {e}");
    let mut from = Decoder::new(Cursor::new(bytes)).read_info().map_err(no)?;
    let size = from.output_buffer_size().ok_or("the PNG is too large")?;
    let mut data = vec![0; size];
    let info = from.next_frame(&mut data).map_err(no)?;
    if (info.color_type, info.bit_depth) != (ColorType::Rgb, BitDepth::Eight) {
        return Err("the PNG is none of ours".into());
    }
    let long = |v: u32| i32::try_from(v).map_err(|_| "the PNG is too large");
    let pixels = data.as_chunks::<3>().0.iter();
    Ok(Canvas {
        w: long(info.width)?,
        h: long(info.height)?,
        bgra: pixels.flat_map(|[r, g, b]| [*b, *g, *r, u8::MAX]).collect(),
    })
}

/// How long the picture that came at `at_us` shows until `next_us`, in parts of a second.
fn shows(at_us: i64, next_us: i64) -> u16 {
    u16::try_from((next_us - at_us).max(0) / US_PER).unwrap_or(u16::MAX)
}

/// The pictures `frames` of a film, each with its time in µs and all `w` by `h` pixels, as one animated PNG that plays
/// once; `times` are the same times, and the last picture shows for `rest_ms`.
pub fn film(
    frames: impl Iterator<Item = Canvas>,
    times: &[i64],
    (w, h): (i32, i32),
    rest_ms: u64,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut e = Encoder::new(&mut out, side(w), side(h));
    e.set_depth(BitDepth::Eight);
    e.set_color(ColorType::Rgb);
    e.set_compression(Compression::Balanced);
    let count = u32::try_from(times.len()).unwrap_or(u32::MAX);
    e.set_animated(count, 1).map_err(fail)?;
    e.set_blend_op(BlendOp::Source).map_err(fail)?;
    e.set_dispose_op(DisposeOp::None).map_err(fail)?;
    let mut to = e.write_header().map_err(fail)?;
    let rest = i64::try_from(rest_ms).unwrap_or(0) * 1000;
    let last = times.last().map(|t| t + rest);
    let next = times.iter().copied().skip(1).chain(last);
    let mut before: Option<Canvas> = None;
    for ((c, at), next) in frames.zip(times).zip(next) {
        let part = before.as_ref().map_or_else(|| all(&c), |b| part_of(b, &c));
        to.set_frame_delay(shows(*at, next), PER_S).map_err(fail)?;
        if before.is_some() {
            // The part must fit wherever the last one lay, so it moves to the corner first.
            to.reset_frame_position().map_err(fail)?;
            to.set_frame_dimension(side(part.w), side(part.h))
                .map_err(fail)?;
            to.set_frame_position(side(part.x), side(part.y))
                .map_err(fail)?;
        }
        to.write_image_data(&rgb(&piece(&c.bgra, c.w, part)))
            .map_err(fail)?;
        before = Some(c);
    }
    to.finish().map_err(fail)?;
    Ok(out)
}

/// The whole of `c`.
fn all(c: &Canvas) -> Rect {
    super::area::rect(0, 0, c.w, c.h)
}

/// What changed from `a` to `b`; one pixel when nothing did, as a PNG has no empty part.
fn part_of(a: &Canvas, b: &Canvas) -> Rect {
    let part = changed(&a.bgra, &b.bgra, a.w);
    if len(part.w) == 0 {
        super::area::rect(0, 0, 1, 1)
    } else {
        part
    }
}

#[cfg(test)]
mod tests;
