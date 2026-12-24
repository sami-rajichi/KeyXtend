//! Tests of the pictures in which things were clicked, carried and dropped, and a text was marked.

use super::*;

#[test]
fn a_carried_file_leaves_its_old_place_and_the_badge_says_so_before_the_edge() {
    for (lang, tip) in [("en", 86), ("fr", 86), ("ar", 70)] {
        let m = set("carry", lang).make("mouse-carry").expect("a picture");
        assert_eq!((m.picture.w, m.picture.h), (552, 225), "{lang}");
        let badge = mark(&m, "badge");
        assert_eq!(badge.x, 3 * (tip + 16), "{lang}");
        assert!(
            badge.w > 3 * 40 && badge.x + badge.w <= 552 - 11,
            "{lang}: {badge:?}"
        );
        let [from, file, folder] = ["from", "file", "folder"].map(|n| mark(&m, n));
        assert_eq!((from.w, file.w, folder.w), (102, 102, 102), "{lang}");
        let free = [from, folder]
            .iter()
            .all(|r| area::meet(badge, *r).is_none());
        assert!(
            free,
            "{lang}: the badge touches neither: {badge:?} {from:?} {folder:?}"
        );
        let order = if lang == "ar" {
            folder.x < file.x && file.x < from.x
        } else {
            from.x < file.x && file.x < folder.x
        };
        assert!(order, "{lang}: {from:?} {file:?} {folder:?}");
        assert_eq!(
            (from.x - file.x).abs(),
            if lang == "ar" { 243 } else { 171 }
        );
    }
}

#[test]
fn a_text_is_marked_from_its_second_word_to_its_last_letter() {
    for lang in ["en", "fr", "ar"] {
        let set = set("text", lang);
        let m = set.make("mouse-text").expect("a picture");
        assert_eq!((m.picture.w, m.picture.h), (736, 240), "{lang}");
        let [from, text, to] = ["from", "text", "to"].map(|n| mark(&m, n));
        assert_eq!((from.w, to.w), (6, 6), "{lang}: 2 units");
        let (left, right) = if lang == "ar" { (to, from) } else { (from, to) };
        assert_eq!(
            (left.x, right.x + right.w),
            (text.x, text.x + text.w),
            "{lang}"
        );
        let line = set.stage.dry.desks[0]
            .1
            .whole_of(&Spot::Line)
            .expect("a line");
        let share = f64::from(text.w) / f64::from(line.w);
        assert!((0.6..0.99).contains(&share), "{lang}: {share}");
        let badge = mark(&m, "badge");
        // The pointer stands past the full stop, 1.5 units from the last letter, in Arabic 6.5.
        let tip = if lang == "ar" {
            text.x - 20
        } else {
            text.x + text.w + 4
        };
        assert!(
            (badge.x - tip - 3 * 16).abs() <= 3,
            "{lang}: at its true place, {badge:?}"
        );
        assert!(badge.y > text.y + text.h, "{lang}: below the line");
        let clear = area::grown(area::rect(0, 0, m.picture.w, m.picture.h), -14);
        assert!(
            area::holds(clear, badge),
            "{lang}: whole, 7 page units from an edge"
        );
        assert!(m.contrast.is_some(), "{lang}: the thin pointer is measured");
    }
}

#[test]
fn a_dropped_file_looks_out_of_its_folder() {
    let m = set("dropped", "en")
        .make("mouse-dropped")
        .expect("a picture");
    let (folder, file) = (mark(&m, "folder"), mark(&m, "file"));
    assert_eq!((m.picture.w, m.picture.h), (286, 169));
    assert_eq!(area::point(folder, [0.5, 0.5]), Point { x: 143, y: 85 });
    assert!(file.y < folder.y && file.y + file.h > folder.y, "{file:?}");
    assert!(file.w < folder.w && file.h * 3 < folder.h);
}

#[test]
fn two_of_four_files_are_chosen_and_arabic_counts_them_from_the_right() {
    for (lang, first, second) in [("en", 21, 277), ("ar", 405, 149)] {
        let m = set("files", lang).make("mouse-files").expect("a picture");
        assert_eq!((m.picture.w, m.picture.h), (552, 174));
        let [a, b] = ["first", "second"].map(|n| mark(&m, n));
        assert_eq!((a.w, b.w, a.y), (126, 126, b.y), "{lang}");
        assert!(
            (a.x - first).abs() <= 1 && (b.x - second).abs() <= 1,
            "{lang}: {a:?} {b:?}"
        );
    }
}
