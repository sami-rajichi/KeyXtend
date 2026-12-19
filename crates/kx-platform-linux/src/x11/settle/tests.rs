use super::*;

/// A rect.
const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

/// A desktop of one 1280 by 800 screen, as a test PC had it.
const ONE: [(Rect, bool); 1] = [(r(0, 0, 1280, 800), true)];

#[test]
fn a_work_area_left_in_the_old_scale_is_read_in_the_new_one() {
    // What Plasma 6.6.7 wrote after each change, and the panel's top edge in pixels.
    for (desk, area, top, what) in [
        ([853, 533], r(0, 0, 853, 487), 730, "100 % to 150 %"),
        ([1024, 640], r(0, 0, 1024, 594), 742, "100 % to 125 %"),
        ([1066, 666], r(0, 0, 1066, 609), 731, "125 % to 150 %"),
        ([1792, 1120], r(0, 0, 1792, 1040), 742, "175 % to 125 %"),
        ([1600, 1000], r(0, 0, 1600, 943), 754, "125 % to 100 %"),
    ] {
        assert_eq!(settle(area, &desk, &ONE), r(0, 0, 1280, top), "{what}");
    }
    let top = settle(r(0, 66, 1920, 1134), &[1920, 1200], &ONE);
    assert_eq!(top, r(0, 44, 1280, 756), "a panel at the top");
    let sides = settle(r(45, 0, 763, 487), &[853, 533], &ONE);
    assert_eq!(sides, r(68, 0, 1144, 730), "panels on three sides");
    let two = [(r(0, 0, 1280, 800), true), (r(1280, 0, 1280, 800), false)];
    let wide = settle(r(0, 0, 1706, 487), &[1706, 533], &two);
    assert_eq!(wide, r(0, 0, 2560, 730), "two screens");
}

#[test]
fn a_work_area_in_pixels_stays_as_it_is() {
    for (desk, area, what) in [
        (&[853, 533][..], r(0, 0, 1280, 731), "a login at 150 %"),
        (&[853, 533], r(66, 0, 1214, 731), "two panels there"),
        (&[1600, 1000], r(0, 0, 1280, 754), "a panel changed since"),
        (&[1280, 800], r(0, 0, 900, 500), "wide margins, no scale"),
        (&[5120, 800], r(0, 0, 1280, 760), "a desktop of four views"),
        (&[], r(0, 0, 900, 500), "no size"),
        (&[853], r(0, 0, 800, 500), "half a size"),
        (&[0, 0], r(0, 0, 0, 0), "an empty size"),
    ] {
        assert_eq!(settle(area, desk, &ONE), area, "{what}");
    }
    let area = r(0, 0, 853, 487);
    assert_eq!(settle(area, &[853, 533], &[]), area, "no screen");
}
