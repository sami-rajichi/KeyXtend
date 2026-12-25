//! Tests of the film: it keeps each change once, gives every picture back whole and says which one showed when.

use super::*;

/// A box of 4 by 3 pixels at (10, 20).
pub const BOX: Rect = Rect {
    x: 10,
    y: 20,
    w: 4,
    h: 3,
};

/// A copy at `at_us` in which each pixel of `marks` is `v` and the rest is 0.
pub fn copy(at_us: i64, v: u8, marks: &[(usize, usize)]) -> Copy {
    let mut bgra = vec![0; 4 * 3 * PIXEL];
    for &(x, y) in marks {
        bgra[(y * 4 + x) * PIXEL] = v;
    }
    Copy {
        at_us,
        bgra,
        lost: Some(0),
        pointer: None,
    }
}

/// A film of `copies`.
pub fn film(copies: &[Copy]) -> Film {
    let mut f = Film::new(BOX, 1);
    for c in copies {
        f.add(c.clone()).expect("added");
    }
    f
}

#[test]
fn a_change_is_the_smallest_box_around_what_differs() {
    let (a, b) = (copy(0, 9, &[]), copy(1, 9, &[(1, 1), (3, 2)]));
    assert_eq!(changed(&a.bgra, &b.bgra, 4), area::rect(1, 1, 3, 2));
    assert_eq!(changed(&a.bgra, &a.bgra, 4), Rect::default());
}

#[test]
fn it_keeps_what_changed_and_gives_each_picture_back_whole() {
    let copies = [
        copy(100, 7, &[(0, 0)]),
        copy(200, 7, &[(0, 0)]),
        copy(300, 7, &[(0, 0), (2, 1)]),
        copy(400, 7, &[(2, 1)]),
    ];
    let f = film(&copies);
    assert_eq!(f.count(), 3, "the second changed nothing");
    let back: Vec<_> = f.play(0).collect();
    let want = [&copies[0], &copies[2], &copies[3]];
    for ((at, got), want) in back.iter().zip(want) {
        assert_eq!((*at, &got.bgra), (want.at_us, &want.bgra));
    }
    assert_eq!(f.play(2).count(), 1);
    assert_eq!(f.picture(1).expect("one").bgra, copies[2].bgra);
}

#[test]
fn the_picture_at_a_time_is_the_one_the_screen_still_showed() {
    let f = film(&[copy(100, 1, &[(0, 0)]), copy(300, 2, &[(0, 0)])]);
    let at = [50, 100, 299, 300, 900].map(|t| f.showing(t));
    assert_eq!(at, [Some(0), Some(0), Some(0), Some(1), Some(1)]);
    assert_eq!(Film::new(BOX, 1).showing(5), None);
}

#[test]
fn a_moved_pointer_is_a_picture_of_its_own_and_lost_ones_are_counted() {
    let with = |at_us, x, lost| Copy {
        pointer: Some(Point { x, y: 1 }),
        lost: Some(lost),
        ..copy(at_us, 1, &[])
    };
    let f = film(&[with(1, 5, 9), with(2, 5, 0), with(3, 6, 2)]);
    assert_eq!(
        (f.count(), f.looks().lost()),
        (2, Some(2)),
        "what went by before the start is not lost"
    );
    assert_eq!(f.pointer(1), Some(Point { x: 6, y: 1 }));
    assert_eq!(f.picture(1).expect("whole").bgra, copy(0, 1, &[]).bgra);
}

#[test]
fn a_film_past_its_memory_or_of_another_size_is_refused() {
    let mut small = Film::new(BOX, 0);
    assert!(
        small
            .add(copy(1, 1, &[]))
            .expect_err("full")
            .contains("max_mb")
    );
    let mut wrong = Film::new(area::rect(0, 0, 5, 3), 1);
    assert!(wrong.add(copy(1, 1, &[])).is_err());
}

#[test]
fn what_was_drawn_in_a_part_grows_with_each_change_and_says_when_it_was_all_there() {
    let f = film(&[
        copy(100, 7, &[(0, 0)]),
        copy(200, 7, &[(0, 0), (1, 1)]),
        copy(300, 7, &[(0, 0), (1, 1), (3, 0)]),
        copy(400, 7, &[(0, 0), (1, 1), (3, 0), (2, 2)]),
    ]);
    let part = area::rect(11, 21, 3, 2);
    let drawn: Vec<_> = f.drawn(part, 0).collect();
    let want = [
        (1, area::rect(11, 21, 1, 1)),
        (2, area::rect(11, 21, 1, 1)),
        (3, area::rect(11, 21, 2, 2)),
    ];
    assert_eq!(drawn, want, "the third change lies outside the part");
    assert_eq!(f.drawn(part, 1).last(), Some((3, area::rect(12, 22, 1, 1))));
    assert_eq!(f.drawn(part, 3).count(), 0, "nothing comes after the last");
    let outside = f.drawn(area::rect(90, 90, 5, 5), 0).last();
    assert_eq!(outside, Some((3, Rect::default())));
}
