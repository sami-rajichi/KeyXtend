//! Lets the page's own paper through the app's pictures. They are taken on a ground of one flat colour, and no lamp lights
//! the page alike everywhere, so that this ground would show as a box around each of them.

use kx_theme::Rgba;

use super::png;

/// Where a picture's head says of which kind it is, and the kind whose points name colours of a list.
const KIND_AT: usize = 9;
const INDEXED: u8 = 3;
/// The bytes of a colour in a picture's list of them.
const COLOUR: usize = 3;
/// How far each part of a colour may be from the shade it stands for, as few colours stand for many.
const NEAR: u32 = 1;

/// The indexed picture `bytes` with `ground` clear, and its shades, which are the shadows on it, as black that lets it
/// through. Any other picture stays as it is.
pub(super) fn through(bytes: &[u8], ground: Rgba) -> Vec<u8> {
    let same = || bytes.to_vec();
    let Ok((parts, _)) = png::parts(bytes) else {
        return same();
    };
    let named = |name| parts.iter().find(move |part| part.name == name);
    let indexed = named(png::HEAD).is_some_and(|head| head.body.get(KIND_AT) == Some(&INDEXED));
    if !indexed || named(png::CLEAR).is_some() {
        return same();
    }
    let mut made = png::START.to_vec();
    for part in &parts {
        if part.name == png::COLOURS {
            let (colours, solid) = cleared(part.body, ground);
            made.extend(png::part(*png::COLOURS, &colours));
            made.extend(png::part(*png::CLEAR, &solid));
        } else {
            made.extend(part.all);
        }
    }
    made
}

/// The list `colours` with black for the ground and its shades, and how solid each of them is.
fn cleared(colours: &[u8], ground: Rgba) -> (Vec<u8>, Vec<u8>) {
    let each = colours.as_chunks::<COLOUR>().0.iter().map(|colour| {
        let dark = darkness(*colour, ground);
        dark.map_or((*colour, u8::MAX), |dark| ([0; COLOUR], dark))
    });
    let (colours, solid): (Vec<_>, _) = each.unzip();
    (colours.concat(), solid)
}

/// How solid black gives `colour` on the `ground`, if anything does.
fn darkness(colour: [u8; COLOUR], ground: Rgba) -> Option<u8> {
    let pairs = [ground.r, ground.g, ground.b].map(u32::from);
    let pairs = pairs.into_iter().zip(colour.map(u32::from));
    let full = u32::from(u8::MAX);
    // The lightest part tells the shade the most closely.
    let (most, there) = pairs.clone().max()?;
    let left = ((there * full + most / 2) / most.max(1)).min(full);
    let fits = |(under, seen): (u32, u32)| {
        let shown = (under * left + full / 2) / full;
        shown.abs_diff(seen) <= NEAR
    };
    let all = pairs.into_iter().all(fits);
    all.then(|| u8::try_from(full - left).unwrap_or(u8::MAX))
}

#[cfg(test)]
mod tests {
    use ::png::{BitDepth, ColorType, Decoder, Encoder, Transformations};

    use super::*;

    const GROUND: Rgba = Rgba {
        r: 59,
        g: 51,
        b: 42,
        a: u8::MAX,
    };

    /// A picture one point high with the points `row` of a kind, and its list of colours, if it has one.
    fn picture(kind: ColorType, row: &[u8], wide: u32, list: Option<&[u8]>) -> Vec<u8> {
        let mut made = Vec::new();
        let mut coder = Encoder::new(&mut made, wide, 1);
        coder.set_color(kind);
        coder.set_depth(BitDepth::Eight);
        if let Some(list) = list {
            coder.set_palette(list.to_vec());
        }
        let mut writer = coder.write_header().unwrap();
        writer.write_image_data(row).unwrap();
        writer.finish().unwrap();
        made
    }

    /// Its points as red, green, blue and how solid they are, as a browser reads them.
    fn points(bytes: &[u8]) -> Vec<[u8; 4]> {
        let mut decoder = Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(Transformations::ALPHA);
        let mut reader = decoder.read_info().unwrap();
        let mut out = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut out).unwrap();
        out.as_chunks().0.to_vec()
    }

    /// The points of an indexed picture that shows each of `colours` once, after the ground was taken out of it.
    fn seen<const N: usize>(colours: [[u8; COLOUR]; N]) -> Vec<[u8; 4]> {
        let row: Vec<u8> = (0..u8::try_from(N).unwrap()).collect();
        let wide = u32::try_from(N).unwrap();
        let made = picture(ColorType::Indexed, &row, wide, Some(&colours.concat()));
        points(&through(&made, GROUND))
    }

    #[test]
    fn the_ground_is_clear_and_a_shadow_on_it_is_black_that_lets_it_through() {
        // Shares of 0.97 and of a half of the ground, rounded; and black.
        let found = seen([[59, 51, 42], [57, 49, 41], [30, 25, 21], [0, 0, 0]]);
        assert_eq!(found[0], [0, 0, 0, 0]);
        assert_eq!(found[1], [0, 0, 0, 9]);
        assert_eq!(found[2], [0, 0, 0, 125]);
        assert_eq!(found[3], [0, 0, 0, 255]);
    }

    #[test]
    fn over_the_ground_all_looks_as_it_was() {
        let was = [[59, 51, 42], [55, 48, 39], [44, 38, 31], [15, 13, 11]];
        for (found, was) in seen(was).iter().zip(was) {
            let share = u32::from(u8::MAX - found[3]);
            for (under, was) in [GROUND.r, GROUND.g, GROUND.b].into_iter().zip(was) {
                let shown = (u32::from(under) * share + 127) / 255;
                assert!(shown.abs_diff(u32::from(was)) <= NEAR, "{shown} for {was}");
            }
        }
    }

    #[test]
    fn what_is_lighter_or_of_another_colour_stays() {
        let things = [[80, 72, 62], [42, 40, 38], [230, 184, 48], [255, 255, 255]];
        let same = things.map(|[r, g, b]| [r, g, b, 255]);
        assert_eq!(seen(things), same);
    }

    #[test]
    fn a_picture_with_all_colours_stays_as_it_is() {
        let made = picture(ColorType::Rgb, &[59, 51, 42], 1, None);
        assert_eq!(through(&made, GROUND), made);
        assert_eq!(through(b"no picture", GROUND), b"no picture");
    }

    #[test]
    fn a_picture_that_is_clear_somewhere_already_stays_as_it_is() {
        let made = picture(ColorType::Indexed, &[0], 1, Some(&[59, 51, 42]));
        let once = through(&made, GROUND);
        assert_ne!(once, made);
        assert_eq!(through(&once, GROUND), once);
    }
}
