//! Tests of the written files, read back with the PNG reader.

use std::io::Cursor;

use kx_theme::Rgba;
use png::{Decoder, Transformations};

use super::*;

const RULE: Palette = Palette {
    most: 256,
    off_by: 6,
};
/// The parts a cut picture may have; the website's builder refuses any other.
const PARTS: [&[u8; 4]; 4] = [b"IHDR", b"PLTE", b"IDAT", b"IEND"];

/// A canvas in which each pixel has a colour of its own.
fn many() -> Canvas {
    let mut c = Canvas::new(64, 64, Rgba::BLACK);
    for (n, p) in c.bgra.chunks_mut(PIXEL).enumerate() {
        let v = |k: usize| u8::try_from(k % 256).expect("a byte");
        p[..3].copy_from_slice(&[v(n % 64 * 4), v(n / 64 * 4), v(n * n)]);
    }
    c
}

/// The names of the parts of the PNG `bytes`.
fn parts(bytes: &[u8]) -> Vec<[u8; 4]> {
    let (mut at, mut names) = (8, Vec::new());
    while at < bytes.len() {
        let long = u32::from_be_bytes(bytes[at..at + 4].try_into().expect("a length"));
        names.push(bytes[at + 4..at + 8].try_into().expect("a name"));
        at += 12 + usize::try_from(long).expect("fits");
    }
    names
}

/// The PNG `bytes` as red, green and blue.
fn read(bytes: &[u8]) -> Vec<u8> {
    let mut d = Decoder::new(Cursor::new(bytes));
    d.set_transformations(Transformations::EXPAND);
    let mut r = d.read_info().expect("a PNG");
    let mut px = vec![0; r.output_buffer_size().expect("a size")];
    let info = r.next_frame(&mut px).expect("pixels");
    px.truncate(info.buffer_size());
    px
}

#[test]
fn a_picture_of_few_colours_takes_a_palette_and_comes_back_exact() {
    let mut c = Canvas::new(40, 30, Rgba::WHITE);
    c.lay(3, 4, Rgba::BLACK, 1.0);
    let bytes = picture(&c, &RULE).expect("a PNG");
    assert_eq!(bytes[25], 3, "a palette");
    assert_eq!(read(&bytes), rgb(&c.bgra));
}

#[test]
fn a_picture_of_many_colours_keeps_them() {
    let bytes = picture(&many(), &RULE).expect("a PNG");
    assert_eq!(bytes[25], 2, "all colours");
    assert_eq!(read(&bytes), rgb(&many().bgra));
    assert_eq!(read(&whole(&many()).expect("a PNG")), rgb(&many().bgra));
}

#[test]
fn a_whole_picture_reads_back_as_it_was_and_another_kind_is_refused() {
    let c = many();
    assert_eq!(super::read(&whole(&c).expect("a PNG")), Ok(c.clone()));
    let few = Canvas::new(3, 2, Rgba::WHITE);
    let shelf = picture(&few, &RULE).expect("a PNG");
    assert!(super::read(&shelf).is_err() && super::read(b"none").is_err());
}

#[test]
fn a_picture_holds_nothing_but_its_pixels() {
    for c in [Canvas::new(9, 9, Rgba::WHITE), many()] {
        let names = parts(&picture(&c, &RULE).expect("a PNG"));
        assert!(names.iter().all(|n| PARTS.contains(&n)), "{names:?}");
    }
}

/// A film of three pictures: a pixel comes, moves and stays.
fn frames() -> Vec<Canvas> {
    let with = |x, y| {
        let mut c = Canvas::new(20, 10, Rgba::WHITE);
        c.lay(x, y, Rgba::BLACK, 1.0);
        c
    };
    vec![with(2, 2), with(15, 7), with(15, 7)]
}

#[test]
fn a_film_keeps_every_picture_whole_and_its_time() {
    let times = [1_000_000, 1_006_900, 1_020_000];
    let bytes = film(frames().into_iter(), &times, (20, 10), 500).expect("a film");
    let mut reader = Decoder::new(Cursor::new(&bytes))
        .read_info()
        .expect("a PNG");
    assert_eq!(
        reader
            .info()
            .animation_control()
            .expect("a film")
            .num_frames,
        3
    );
    let mut on = vec![0; 20 * 10 * 3];
    for (want, delay) in frames().iter().zip([69, 131, 5000]) {
        let mut px = vec![0; 20 * 10 * 3];
        reader.next_frame(&mut px).expect("a picture");
        let part = *reader.info().frame_control().expect("its place");
        assert_eq!((part.delay_num, part.delay_den), (delay, PER_S));
        let (x, y, w) = (
            part.x_offset as usize,
            part.y_offset as usize,
            part.width as usize,
        );
        for row in 0..part.height as usize {
            let at = ((y + row) * 20 + x) * 3;
            on[at..at + w * 3].copy_from_slice(&px[row * w * 3..(row + 1) * w * 3]);
        }
        assert_eq!(on, rgb(&want.bgra));
    }
}

#[test]
fn a_film_stores_only_what_changed() {
    let one = film(frames().into_iter().take(1), &[0], (20, 10), 1).expect("a film");
    let all = film(frames().into_iter(), &[0, 1, 2], (20, 10), 1).expect("a film");
    assert!(
        all.len() < one.len() + 2 * 120,
        "{} after {}",
        all.len(),
        one.len()
    );
}
