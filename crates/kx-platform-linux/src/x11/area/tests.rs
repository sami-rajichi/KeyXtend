use super::*;

/// The DPI line's start, from the shipped table.
fn key() -> &'static str {
    &crate::x11::table::TABLE.as_ref().unwrap().resources.dpi
}

/// A rect.
const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn the_dpi_comes_from_the_xft_line_as_qt_reads_it() {
    let gnome = "Xft.antialias:\t1\nXft.dpi:\t192\nXft.hinting:\t1\n";
    assert_eq!(xft_dpi(gnome, key()), Some(192));
    assert_eq!(
        xft_dpi("Xft.dpi:\t96.6\n", key()),
        Some(97),
        "a fraction rounds"
    );
    assert_eq!(
        xft_dpi("Xft.dpi:\t120\nXft.dpi:\t144\n", key()),
        Some(144),
        "the last line wins"
    );
    assert_eq!(
        xft_dpi("Xft.dpi:\t 168 \n", key()),
        Some(168),
        "spaces around"
    );
}

#[test]
fn no_usable_dpi_line_gives_none() {
    for text in [
        "",
        "Xft.dpi: 192\n",
        "*dpi:\t192\n",
        "Xft.dpi:\t0\n",
        "Xft.dpi:\tlarge\n",
        "Xft.dpi:\t-96\n",
    ] {
        assert_eq!(xft_dpi(text, key()), None, "{text:?}");
    }
    assert_eq!(xft_dpi("Xft.dpi:\t1e99\n", key()), None, "past u32");
}

#[test]
fn rects_share_their_common_part_or_nothing() {
    assert_eq!(
        intersect(r(0, 0, 100, 50), r(10, 5, 200, 200)),
        Some(r(10, 5, 90, 45))
    );
    assert_eq!(
        intersect(r(0, 0, 10, 10), r(10, 0, 10, 10)),
        None,
        "edges touch"
    );
    assert_eq!(intersect(r(0, 0, 10, 10), r(0, 0, 0, 0)), None);
    assert_eq!(
        intersect(r(i32::MAX - 5, 0, 10, 10), r(i32::MAX - 8, 0, 10, 10)),
        Some(r(i32::MAX - 5, 0, 7, 10)),
        "no overflow at the far edge"
    );
}

#[test]
fn the_shown_desktops_work_area_is_picked_else_the_first() {
    let values = [0, 32, 1920, 1048, 0, 0, 1920, 1080];
    assert_eq!(desktop_area(&values, Some(1)), Some(r(0, 0, 1920, 1080)));
    assert_eq!(desktop_area(&values, Some(0)), Some(r(0, 32, 1920, 1048)));
    assert_eq!(
        desktop_area(&values, Some(7)),
        Some(r(0, 32, 1920, 1048)),
        "past the list"
    );
    assert_eq!(desktop_area(&values, None), Some(r(0, 32, 1920, 1048)));
    assert_eq!(desktop_area(&values[..3], None), None, "a short list");
    assert_eq!(desktop_area(&[u32::MAX, 0, 1, 1], None), None, "past i32");
}

#[test]
fn each_monitor_is_cut_to_the_work_area_or_kept_whole() {
    let left = (r(0, 0, 1920, 1080), false);
    let right = (r(1920, 0, 2560, 1440), true);
    let area = Some(r(0, 32, 4480, 1048));
    let got = screens(&[left, right], &[], area, Some(96));
    assert_eq!(got[0].rect, r(0, 32, 1920, 1048));
    assert_eq!(got[1].rect, r(1920, 32, 2560, 1048));
    let away = screens(&[left], &[], Some(r(5000, 0, 10, 10)), None);
    assert_eq!(away[0].rect, left.0, "an area that misses the monitor");
    let bare = screens(&[left], &[], None, None);
    assert_eq!(
        (bare[0].rect, bare[0].dpi),
        (left.0, BASE_DPI),
        "no window manager, no Xft.dpi"
    );
}

#[test]
fn exactly_one_screen_is_primary() {
    let m = |x| (r(x, 0, 10, 10), false);
    let flagged = screens(&[m(0), (r(10, 0, 10, 10), true)], &[], None, None);
    assert_eq!(
        flagged.iter().map(|s| s.primary).collect::<Vec<_>>(),
        [false, true]
    );
    let none = screens(&[m(0), m(10)], &[], None, None);
    assert_eq!(
        none.iter().map(|s| s.primary).collect::<Vec<_>>(),
        [true, false],
        "the first"
    );
    assert!(screens(&[], &[], None, None).is_empty());
}

#[test]
fn mixed_scales_through_xwayland_share_the_one_dpi_x11_reports() {
    // Edge case 13: X11 has one Xft.dpi, and Qt's xcb plugin scales every screen by it, so the port does too.
    let laptop = (r(0, 0, 2880, 1800), true);
    let monitor = (r(2880, 0, 1920, 1080), false);
    let got = screens(&[laptop, monitor], &[], None, Some(192));
    assert!(got.iter().all(|s| s.dpi == 192), "{got:?}");
}

#[test]
fn a_shape_rect_fits_x11s_sixteen_bit_fields() {
    assert_eq!(short(r(10, -5, 300, 40)), (10, -5, 300, 40));
    assert_eq!(
        short(r(40_000, -40_000, 70_000, -3)),
        (i16::MAX, i16::MIN, u16::MAX, 0)
    );
}

#[test]
fn mutters_per_monitor_work_areas_cut_each_monitor_as_gtk_does() {
    // GTK's `_gdk_x11_screen_get_monitor_work_area`: each listed area that meets the monitor narrows it in turn.
    let (left, right) = (r(0, 0, 1920, 1080), r(1920, 0, 2560, 1440));
    let listed = [0, 32, 1920, 1048, 1920, 0, 2560, 1400];
    assert_eq!(monitor_area(left, &listed), Some(r(0, 32, 1920, 1048)));
    assert_eq!(monitor_area(right, &listed), Some(r(1920, 0, 2560, 1400)));
    assert_eq!(
        monitor_area(r(9000, 0, 10, 10), &listed),
        Some(r(9000, 0, 10, 10)),
        "none meets it"
    );
    assert_eq!(monitor_area(left, &[]), None, "no list");
    assert_eq!(monitor_area(left, &listed[..5]), None, "a broken list");
    assert_eq!(monitor_area(left, &[u32::MAX, 0, 1, 1]), None, "past i32");
}

#[test]
fn a_per_monitor_work_area_wins_over_the_desktops_one() {
    let left = (r(0, 0, 1920, 1080), true);
    let whole = Some(r(0, 0, 1920, 1000));
    let got = screens(&[left], &[0, 32, 1920, 1048], whole, None);
    assert_eq!(got[0].rect, r(0, 32, 1920, 1048));
    assert_eq!(
        screens(&[left], &[], whole, None)[0].rect,
        r(0, 0, 1920, 1000),
        "the desktop's area"
    );
}
