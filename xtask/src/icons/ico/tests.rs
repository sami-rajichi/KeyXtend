use super::*;

/// Where the tests switch to PNG.
const PNG_FROM: u16 = 4;

/// A picture of `px` pixels whose values all differ from their neighbours', its first pixel clear.
fn picture_of(px: u16) -> Frame {
    let len = usize::from(px) * usize::from(px) * CHANNELS;
    let mut rgba: Vec<u8> = (1..=251).cycle().take(len).collect();
    rgba[..CHANNELS].fill(0);
    Frame::new(px, rgba).unwrap()
}

/// The little-endian number in the four bytes of `bytes` from `at`.
fn word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

#[test]
fn the_head_names_each_picture_its_size_and_its_place() {
    let frames = [picture_of(3), picture_of(4)];
    let ico = write(&frames, PNG_FROM).unwrap();
    assert_eq!(ico[..HEAD_LEN], [0, 0, 1, 0, 2, 0]);
    let mut from = HEAD_LEN + 2 * ENTRY_LEN;
    for (i, frame) in frames.iter().enumerate() {
        let entry = &ico[HEAD_LEN + i * ENTRY_LEN..][..ENTRY_LEN];
        let side = u8::try_from(frame.px).unwrap();
        assert_eq!(entry[..8], [side, side, 0, 0, 1, 0, 32, 0]);
        assert_eq!(word(entry, 12), from, "pictures follow each other");
        from += word(entry, 8);
    }
    assert_eq!(from, ico.len(), "nothing after the last picture");
}

#[test]
fn small_pictures_are_bitmaps_from_the_bottom_with_a_mask_and_large_ones_png() {
    let frames = [picture_of(3), picture_of(4)];
    let ico = write(&frames, PNG_FROM).unwrap();
    let start = HEAD_LEN + 2 * ENTRY_LEN;
    let map = &ico[start..][..word(&ico, HEAD_LEN + 8)];
    assert_eq!((word(map, 0), word(map, 4), word(map, 8)), (40, 3, 6));
    assert_eq!(map.len(), 40 + 3 * 3 * 4 + 3 * 4, "head, colours and mask");
    let [r, g, b, a] = frames[0].pixels().nth(6).unwrap();
    assert_eq!(map[40..44], [b, g, r, a], "the bottom row comes first");
    let mask = &map[40 + 36..];
    assert_eq!(
        mask,
        [0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0, 0, 0],
        "the clear pixel"
    );
    assert!(ico[start + map.len()..].starts_with(PNG_MAGIC));
}

#[test]
fn an_icon_reads_back_as_written_up_to_256_pixels() {
    let frames = vec![picture_of(3), picture_of(33), picture_of(256)];
    let ico = write(&frames, 256).unwrap();
    assert_eq!(
        ico[HEAD_LEN + 2 * ENTRY_LEN..][..2],
        [0, 0],
        "0 stands for 256"
    );
    assert_eq!(read(&ico, 256), Some(frames));
    assert!(write(&[picture_of(257)], 256).is_err(), "too large");
}

#[test]
fn a_cut_or_spoilt_icon_is_refused() {
    let ico = write(&[picture_of(3), picture_of(4)], PNG_FROM).unwrap();
    for len in 0..ico.len() {
        assert_eq!(read(&ico[..len], PNG_FROM), None, "cut at {len}");
    }
    for at in [2, HEAD_LEN, HEAD_LEN + 6, HEAD_LEN + 2 * ENTRY_LEN + 4] {
        let mut spoilt = ico.clone();
        spoilt[at] = 0;
        assert_eq!(read(&spoilt, PNG_FROM), None, "spoilt at {at}");
    }
}

#[test]
fn a_picture_in_the_other_form_or_bytes_nobody_names_are_refused() {
    let frames = [picture_of(3), picture_of(4)];
    let ico = write(&frames, PNG_FROM).unwrap();
    assert_eq!(read(&ico, PNG_FROM).as_deref(), Some(frames.as_slice()));
    assert_eq!(read(&ico, 3), None, "a bitmap of 3 pixels, not PNG");
    assert_eq!(read(&ico, 5), None, "a PNG of 4 pixels, not a bitmap");
    let longer = [ico.as_slice(), &[0]].concat();
    assert_eq!(
        read(&longer, PNG_FROM),
        None,
        "a byte after the last picture"
    );
}
