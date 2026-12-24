//! Whether Settings' parts keep their places across languages (ADR-0020): each part's box from the window's corner,
//! compared at its start and end edges and its middle height within a tolerance, as fonts differ a little while a
//! mirrored part moves far.

use windows::Win32::Foundation::RECT;

/// `r` measured from the top-left corner of window box `win`.
pub fn within(r: RECT, win: RECT) -> RECT {
    RECT {
        left: r.left.saturating_sub(win.left),
        top: r.top.saturating_sub(win.top),
        right: r.right.saturating_sub(win.left),
        bottom: r.bottom.saturating_sub(win.top),
    }
}

/// The left edge, the right edge and twice the middle height of `r`, wide enough never to overflow.
fn marks(r: &RECT) -> [i64; 3] {
    let middle = i64::from(r.top) + i64::from(r.bottom);
    [i64::from(r.left), i64::from(r.right), middle]
}

/// True when `a` and `b` sit within `px` of each other at each edge and in the middle.
fn kept(a: &RECT, b: &RECT, px: u32) -> bool {
    let (a, b, px) = (marks(a), marks(b), i64::from(px));
    let [left, right, twice] = [0, 1, 2].map(|i| (a[i] - b[i]).abs());
    left <= px && right <= px && twice <= 2 * px
}

/// The ids among `ids` whose boxes in `a` and `b`, in the same order, differ by more than `px` at the left or right
/// edge or the middle height; a part missing from either reading counts as moved.
pub fn moved(ids: &[String], a: &[Option<RECT>], b: &[Option<RECT>], px: u32) -> Vec<String> {
    let at = |i: usize| match (a.get(i).copied().flatten(), b.get(i).copied().flatten()) {
        (Some(a), Some(b)) => kept(&a, &b, px),
        _ => false,
    };
    let gone = ids.iter().enumerate().filter(|&(i, _)| !at(i));
    gone.map(|(_, id)| id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tolerance the tests allow.
    const PX: u32 = 6;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    /// A reading that found every part, at `boxes`.
    fn seen<const N: usize>(boxes: [RECT; N]) -> [Option<RECT>; N] {
        boxes.map(Some)
    }

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("settings.part.{i}")).collect()
    }

    #[test]
    fn a_box_is_measured_from_the_windows_corner() {
        assert_eq!(
            within(r(130, 250, 180, 270), r(100, 200, 900, 800)),
            r(30, 50, 80, 70)
        );
    }

    #[test]
    fn parts_in_place_pass_within_the_tolerance() {
        let en = seen([r(10, 60, 220, 100), r(700, 4, 740, 40)]);
        let ar = seen([r(12, 58, 216, 102), r(706, 4, 734, 40)]);
        assert_eq!(moved(&ids(2), &en, &ar, PX), Vec::<String>::new());
    }

    #[test]
    fn a_field_taller_in_another_font_keeps_its_place_by_its_middle() {
        let en = seen([r(300, 120, 700, 140)]);
        let ar = seen([r(300, 114, 700, 146)]);
        assert_eq!(moved(&ids(1), &en, &ar, PX), [""; 0]);
    }

    #[test]
    fn a_part_past_the_tolerance_or_mirrored_is_named() {
        let en = seen([
            r(10, 60, 220, 100),
            r(700, 4, 740, 40),
            r(300, 120, 700, 140),
        ]);
        let ar = seen([
            r(10, 60, 227, 100),
            r(60, 4, 100, 40),
            r(300, 127, 700, 147),
        ]);
        assert_eq!(moved(&ids(3), &en, &ar, PX), ids(3));
        let one = PX.cast_signed();
        let edge = seen([r(10 + one, 60, 220, 100)]);
        assert!(
            moved(&ids(1), &en[..1], &edge, PX).is_empty(),
            "the tolerance itself passes"
        );
    }

    #[test]
    fn a_part_missing_from_either_reading_is_named_alone() {
        let en = seen([r(10, 60, 220, 100), r(700, 4, 740, 40), r(1, 2, 3, 4)]);
        let ar = [en[0], None, en[2]];
        assert_eq!(moved(&ids(3), &en, &ar, PX), ids(3)[1..2]);
        assert_eq!(moved(&ids(3), &ar, &en, PX), ids(3)[1..2]);
        assert_eq!(moved(&ids(3), &en, &en[..2], PX), ids(3)[2..]);
    }

    #[test]
    fn huge_boxes_from_a_broken_reading_never_overflow() {
        let far = seen([r(i32::MIN, i32::MIN, i32::MAX, i32::MAX)]);
        let near = seen([r(0, 0, 1, 1)]);
        assert_eq!(moved(&ids(1), &far, &near, u32::MAX), Vec::<String>::new());
        assert_eq!(moved(&ids(1), &far, &near, PX), ids(1));
        let edge = r(i32::MAX, i32::MAX, 0, 0);
        assert_eq!(within(r(i32::MIN, 0, 0, 0), edge).left, i32::MIN);
    }
}
