use super::*;

/// A picture of `px` pixels, every one of them `pixel`.
fn flat(px: u16, pixel: [u8; CHANNELS]) -> Frame {
    let count = usize::from(px) * usize::from(px);
    Frame::new(px, pixel.repeat(count)).unwrap()
}

#[test]
fn a_picture_holds_exactly_its_pixels() {
    assert!(Frame::new(2, vec![0; 16]).is_some());
    assert!(Frame::new(2, vec![0; 15]).is_none());
    assert!(Frame::new(0, Vec::new()).is_none());
}

#[test]
fn near_pictures_differ_by_no_more_than_the_tolerance() {
    let grey = flat(2, [100, 100, 100, 255]);
    assert!(grey.near(&flat(2, [102, 98, 100, 255]), 2));
    assert!(!grey.near(&flat(2, [103, 100, 100, 255]), 2));
    assert!(
        !grey.near(&flat(2, [100, 100, 100, 252]), 2),
        "the alpha too"
    );
    assert!(
        !grey.near(&flat(3, [100, 100, 100, 255]), 2),
        "another size"
    );
}

#[test]
fn a_faint_pixels_colour_counts_only_as_much_as_it_shows() {
    let faint = flat(1, [200, 0, 0, 2]);
    assert!(faint.near(&flat(1, [100, 0, 0, 2]), 1));
    assert!(!flat(1, [200, 0, 0, 255]).near(&flat(1, [100, 0, 0, 255]), 1));
}

#[test]
fn a_png_reads_back_as_written() {
    let mut frame = flat(3, [10, 20, 30, 40]);
    frame.rgba[..CHANNELS].copy_from_slice(&[1, 2, 3, 0]);
    let png = frame.to_png().unwrap();
    assert!(png.starts_with(PNG_MAGIC));
    assert_eq!(Frame::from_png(&png), Some(frame));
    assert_eq!(Frame::from_png(&png[..png.len() / 2]), None);
    assert_eq!(Frame::from_png(b"not a picture"), None);
}

#[test]
fn a_centred_picture_sits_in_the_middle_of_a_clear_canvas() {
    let red = [255, 0, 0, 255];
    let png = flat(2, red).centred(4, 6).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    assert_eq!((reader.info().width, reader.info().height), (4, 6));
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut rgba).unwrap();
    let at = |x: usize, y: usize| &rgba[(y * 4 + x) * CHANNELS..][..CHANNELS];
    assert_eq!((at(1, 2), at(2, 3)), (&red[..], &red[..]));
    assert_eq!(
        (at(0, 0), at(3, 5), at(1, 1)),
        (&[0; 4][..], &[0; 4][..], &[0; 4][..])
    );
    assert!(flat(5, red).centred(4, 6).is_none(), "too big");
}
