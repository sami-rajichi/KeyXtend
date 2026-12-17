//! Snip's pure parts: the table, a window's frame, and the desktop's picture cut into screens.

use super::frame::framed;
use super::sheet::Sheet;
use super::*;
use kx_module_api::ports::{BGRX_BYTES, Rect};

const CLIENT: Rect = Rect {
    x: 100,
    y: 50,
    w: 400,
    h: 300,
};

#[test]
fn the_shipped_table_reads_with_every_wait_and_four_codes() {
    let t = TABLE.as_ref().expect("the shipped Snip table reads");
    assert!(!t.settle().is_zero() && t.settle() < Duration::from_secs(1));
    assert!(!t.portal.wait().is_zero() && t.portal.shot() > t.portal.wait());
    assert!(!t.portal.title.is_empty() && !t.portal.glob.is_empty());
    let session = t.picture.session(7);
    assert!((1..=64).contains(&t.picture.most_mb), "a frame carries it");
    assert!(session.max_pixels == 7 && session.deadline_ms > 0 && session.memory_mb > 0);
    let c = &t.codes;
    let mut codes = vec![c.lost, c.refused, c.unread, c.pixels];
    codes.sort_unstable();
    codes.dedup();
    assert!(codes.len() == 4 && codes.iter().all(|&c| c < 0));
}

#[test]
fn a_name_typed_without_its_kind_gets_it_once() {
    let full = |name: &str| typed(Path::new(name), "png");
    assert_eq!(full("a"), Path::new("a.png"));
    assert_eq!(full("a.b"), Path::new("a.b.png"));
    assert_eq!(full("a.PNG"), Path::new("a.PNG"));
}

#[test]
fn a_frame_drops_the_apps_own_shadow_or_takes_the_window_managers_border() {
    let seen = framed(CLIENT, &[10, 10, 5, 20], &[]);
    let want = Rect {
        x: 110,
        y: 55,
        w: 380,
        h: 275,
    };
    assert_eq!(seen, want);
    let bordered = framed(CLIENT, &[], &[2, 2, 30, 2]);
    let want = Rect {
        x: 98,
        y: 20,
        w: 404,
        h: 332,
    };
    assert_eq!(bordered, want);
}

#[test]
fn a_window_that_tells_no_sides_or_odd_ones_keeps_its_own_box() {
    for odd in [&[][..], &[1, 2, 3], &[u32::MAX, 0, 0, 0]] {
        assert_eq!(framed(CLIENT, odd, odd), CLIENT);
    }
}

/// The worker's bitmap of a `wide` by `tall` picture whose pixel at each place `paint` gives, rows from the top.
fn bitmap(wide: i32, tall: i32, paint: impl Fn(i32, i32) -> u8) -> Vec<u8> {
    let mut out = vec![0; 40];
    out[..4].copy_from_slice(&40_u32.to_le_bytes());
    out[4..8].copy_from_slice(&wide.to_le_bytes());
    out[8..12].copy_from_slice(&tall.to_le_bytes());
    out[14..16].copy_from_slice(&32_u16.to_le_bytes());
    for y in (0..tall).rev() {
        for x in 0..wide {
            out.extend([paint(x, y); BGRX_BYTES]);
        }
    }
    out
}

/// The first byte of each pixel of `shot`, rows from the top.
fn seen(shot: &kx_module_api::ports::Shot) -> Vec<u8> {
    let bytes = shot.bgrx().expose();
    bytes.chunks(BGRX_BYTES).map(|p| p[0]).collect()
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn each_screen_is_cut_from_its_own_place_in_the_desktops_picture() {
    let dib = bitmap(4, 2, |x, y| u8::try_from(10 * y + x).unwrap());
    let sheet = Sheet::read(&dib).unwrap();
    let left = sheet.cut((4, 2), rect(0, 0, 3, 2)).unwrap();
    assert_eq!(seen(&left), [0, 1, 2, 10, 11, 12]);
    let right = sheet.cut((4, 2), rect(3, 1, 1, 1)).unwrap();
    assert_eq!(seen(&right), [13]);
}

#[test]
fn a_picture_of_a_scaled_desktop_is_averaged_down_or_spread_out() {
    let dib = bitmap(4, 2, |x, _| u8::try_from(10 * x).unwrap());
    let sheet = Sheet::read(&dib).unwrap();
    let half = sheet.cut((2, 1), rect(0, 0, 2, 1)).unwrap();
    assert_eq!(seen(&half), [5, 25], "two pixels across make one");
    let more = sheet.cut((8, 4), rect(0, 0, 4, 1)).unwrap();
    assert_eq!(seen(&more), [0, 0, 10, 10]);
    let odd = sheet.cut((3, 2), rect(0, 0, 3, 2)).unwrap();
    assert_eq!(odd.width(), 3, "a fraction still fills every pixel");
}

#[test]
fn a_part_outside_the_desktop_and_an_odd_bitmap_are_refused() {
    let dib = bitmap(4, 2, |_, _| 1);
    let sheet = Sheet::read(&dib).unwrap();
    for part in [rect(2, 0, 3, 1), rect(-1, 0, 1, 1), rect(0, 0, 0, 1)] {
        assert!(sheet.cut((4, 2), part).is_none(), "{part:?}");
    }
    assert!(sheet.cut((0, 0), rect(0, 0, 0, 0)).is_none());
    assert!(Sheet::read(&dib[..dib.len() - 1]).is_none(), "cut short");
    assert!(Sheet::read(&[]).is_none());
    let mut other = dib.clone();
    other[14] = 24;
    assert!(Sheet::read(&other).is_none(), "another depth");
}
