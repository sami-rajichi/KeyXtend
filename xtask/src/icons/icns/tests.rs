use super::super::frame::PNG_MAGIC;
use super::*;

/// A picture of `px` pixels with runs and single values in every plane.
fn picture_of(px: u16) -> Frame {
    let count = usize::from(px) * usize::from(px);
    let pixel = |(i, at): (usize, u8)| [at, at / 2, at / 7, if i < count / 2 { 0 } else { 255 }];
    let pixels = (0..=250).cycle().take(count).enumerate();
    Frame::new(px, pixels.flat_map(pixel).collect()).unwrap()
}

/// `plane` packed.
fn packed(plane: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    pack(plane, &mut out);
    out
}

#[test]
fn each_size_in_points_gives_a_plain_and_a_retina_picture() {
    assert_eq!(pixels(&[16, 128]), Ok(vec![16, 32, 128, 256]));
    let whole = pixels(&[16, 32, 128, 256, 512]).unwrap();
    assert_eq!(whole, [16, 32, 32, 64, 128, 256, 256, 512, 512, 1024]);
    assert!(pixels(&[16, 24]).unwrap_err().contains("24"));
}

#[test]
fn the_file_names_each_picture_and_counts_every_byte() {
    let frames = [16, 32, 32, 64].map(picture_of);
    let icns = write(&[16, 32], &frames).unwrap();
    let (name, mut body, after) = unblock(&icns).unwrap();
    assert_eq!((name, after), (b"icns".as_slice(), [].as_slice()));
    let planes = b"ARGB".as_slice();
    let held = [
        (b"ic04", planes),
        (b"ic11", PNG_MAGIC),
        (b"ic05", planes),
        (b"ic12", PNG_MAGIC),
    ];
    for (want, form) in held {
        let (name, picture, rest) = unblock(body).unwrap();
        assert_eq!(name, want);
        assert!(picture.starts_with(form), "{}", want.escape_ascii());
        body = rest;
    }
    assert_eq!(body.len(), 0, "nothing after the last picture");
}

#[test]
fn a_plane_packs_its_runs_and_counts_its_plain_bytes() {
    assert_eq!(packed(&[7, 7, 7]), [0x80, 7]);
    assert_eq!(packed(&[7; 130]), [0xFF, 7], "the longest run");
    assert_eq!(packed(&[7; 131]), [0xFF, 7, 0, 7]);
    assert_eq!(packed(&[1, 2, 2, 3, 3, 3]), [2, 1, 2, 2, 0x80, 3]);
    let mixed: Vec<u8> = (0..200).collect();
    let out = packed(&mixed);
    assert_eq!((out[0], out[129]), (127, 71), "128 plain bytes, then 72");
    assert_eq!(unpack_plane(&out, 200), Some((mixed, [].as_slice())));
}

#[test]
fn an_icon_reads_back_as_written() {
    let points = [16, 32];
    let frames: Vec<Frame> = [16, 32, 32, 64].map(picture_of).into();
    let icns = write(&points, &frames).unwrap();
    assert_eq!(read(&points, &icns), Some(frames.clone()));
    assert_eq!(read(&[16], &icns), None, "a picture nobody asked for");
    assert_eq!(read(&[16, 32, 128], &icns), None, "a missing one");
    assert!(write(&[32], &frames).is_err(), "pictures of other sizes");
    assert!(write(&points, &frames[..3]).is_err(), "one picture too few");
}

#[test]
fn a_cut_or_spoilt_icon_is_refused() {
    let icns = write(&[16], &[picture_of(16), picture_of(32)]).unwrap();
    for len in 0..icns.len() {
        assert_eq!(read(&[16], &icns[..len]), None, "cut at {len}");
    }
    for at in [0, 7, 8, 15, 16] {
        let mut spoilt = icns.clone();
        spoilt[at] ^= 1;
        assert_eq!(read(&[16], &spoilt), None, "spoilt at {at}");
    }
}

#[test]
fn a_picture_in_the_other_form_is_refused() {
    let frames = [16, 32].map(picture_of);
    let (small, large) = (&frames[0], &frames[1]);
    let file = |ic04: &[u8], ic11: &[u8]| {
        let body = [
            block(*b"ic04", ic04).unwrap(),
            block(*b"ic11", ic11).unwrap(),
        ];
        block(MAGIC, &body.concat()).unwrap()
    };
    let (small_png, large_png) = (small.to_png().unwrap(), large.to_png().unwrap());
    let right = file(&planes(small), &large_png);
    assert_eq!(read(&[16], &right).as_deref(), Some(frames.as_slice()));
    assert_eq!(
        read(&[16], &file(&small_png, &large_png)),
        None,
        "ic04 as PNG"
    );
    assert_eq!(
        read(&[16], &file(&planes(small), &planes(large))),
        None,
        "ic11 as planes"
    );
}
