//! One square picture in memory, its comparison with another, and its PNG form.

use std::io::Cursor;

use png::{BitDepth, ColorType, Compression, Decoder, Encoder};

/// Bytes of one pixel: red, green, blue and alpha.
pub(super) const CHANNELS: usize = 4;
/// What starts every PNG file.
pub(super) const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

/// One square picture: rows from the top, each pixel red, green, blue and alpha, with the alpha not multiplied in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Frame {
    /// Pixels on each side.
    pub px: u16,
    /// Its bytes, `CHANNELS` to a pixel.
    pub rgba: Vec<u8>,
}

impl Frame {
    /// A picture of `px` from `rgba`; `None` when the bytes do not fill it exactly.
    pub(super) fn new(px: u16, rgba: Vec<u8>) -> Option<Self> {
        let side = usize::from(px);
        (px > 0 && rgba.len() == side * side * CHANNELS).then_some(Self { px, rgba })
    }

    /// Its pixels, in rows from the top.
    pub(super) fn pixels(&self) -> impl Iterator<Item = [u8; CHANNELS]> + '_ {
        let (pixels, _) = self.rgba.as_chunks::<CHANNELS>();
        pixels.iter().copied()
    }

    /// Whether `other` has the same size and no drawn colour or alpha value more than `tolerance` apart.
    pub(super) fn near(&self, other: &Self, tolerance: u8) -> bool {
        let close = |(a, b): ([u8; CHANNELS], [u8; CHANNELS])| {
            let pairs = drawn(a).into_iter().zip(drawn(b));
            pairs.into_iter().all(|(a, b)| a.abs_diff(b) <= tolerance)
        };
        self.px == other.px && self.pixels().zip(other.pixels()).all(close)
    }

    /// The picture as a PNG file.
    pub(super) fn to_png(&self) -> Result<Vec<u8>, String> {
        encode(self.px, self.px, &self.rgba)
    }

    /// The picture centred on a clear canvas of `width` by `height` pixels, as a PNG file; `None` when it does not fit.
    pub(super) fn centred(&self, width: u16, height: u16) -> Option<Vec<u8>> {
        let px = usize::from(self.px);
        let (w, h) = (usize::from(width), usize::from(height));
        let (left, top) = (w.checked_sub(px)? / 2, h.checked_sub(px)? / 2);
        let (stride, row) = (w * CHANNELS, px * CHANNELS);
        let mut rgba = vec![0; stride * h];
        for (y, line) in self.rgba.chunks_exact(row).enumerate() {
            let at = (top + y) * stride + left * CHANNELS;
            rgba[at..at + row].copy_from_slice(line);
        }
        encode(width, height, &rgba).ok()
    }

    /// The square RGBA picture in PNG file `bytes`; `None` for any other file.
    pub(super) fn from_png(bytes: &[u8]) -> Option<Self> {
        let mut reader = Decoder::new(Cursor::new(bytes)).read_info().ok()?;
        let info = reader.info();
        let px = u16::try_from(info.width).ok()?;
        let plain = (info.color_type, info.bit_depth) == (ColorType::Rgba, BitDepth::Eight);
        if !plain || info.height != info.width {
            return None;
        }
        let mut rgba = vec![0; reader.output_buffer_size()?];
        reader.next_frame(&mut rgba).ok()?;
        Self::new(px, rgba)
    }
}

/// `pixel` as a screen adds it: its colours with the alpha multiplied in, as a faint pixel's colour hardly shows.
fn drawn(pixel: [u8; CHANNELS]) -> [u8; CHANNELS] {
    let [colours @ .., alpha] = pixel;
    let [r, g, b] = colours.map(|c| {
        let shown = (u16::from(c) * u16::from(alpha) + 127) / 255;
        u8::try_from(shown).unwrap_or(u8::MAX)
    });
    [r, g, b, alpha]
}

/// `rgba` of `width` by `height` pixels as a PNG file.
fn encode(width: u16, height: u16, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, width.into(), height.into());
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(Compression::High);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests;
