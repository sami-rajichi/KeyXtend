//! Tests of the shelf in a folder of their own.

use kx_test_support::tempdir::TempDir;

use super::*;

const PICTURES: &str = "pictures/shots";
const LIST: &str = "shots.toml";

fn entry(name: &str, lang: &str, look: &str) -> Entry {
    Entry {
        name: name.into(),
        lang: lang.into(),
        look: look.into(),
        size: [232, 280],
        scale: 2.0,
        real: true,
        marks: [("ring".to_string(), [40, 78, 152, 152])].into(),
    }
}

fn open(dir: &TempDir) -> Shelf {
    Shelf::open(dir.path(), PICTURES, LIST).expect("a shelf")
}

fn text(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(LIST)).expect("the list")
}

#[test]
fn a_picture_goes_in_with_its_line_as_the_website_reads_it() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    open(&dir)
        .put(&entry("mouse-ring-half", "en", "day"), b"png")
        .expect("put");
    let file = dir.path().join(PICTURES).join("mouse-ring-half-en-day.png");
    assert_eq!(fs::read(file).expect("the picture"), b"png");
    let want = "\n[[shot]]\nname = \"mouse-ring-half\"\nlang = \"en\"\nlook = \"day\"\nsize = [232, 280]\nscale = 2\n\
                real = true\n\n[shot.marks]\nring = [40, 78, 152, 152]\n";
    assert_eq!(text(&dir), format!("{HEAD}{want}"));
}

#[test]
fn lines_are_sorted_and_the_same_picture_is_replaced() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    let shelf = open(&dir);
    let old = Entry {
        real: false,
        ..entry("b", "en", "day")
    };
    for e in [
        &old,
        &entry("b", "ar", "evening"),
        &entry("a", "fr", "day"),
        &entry("b", "en", "day"),
    ] {
        shelf.put(e, b"png").expect("put");
    }
    let (_, list) = shelf.read().expect("reads");
    let keys: Vec<_> = list
        .shot
        .iter()
        .map(|e| stem(&e.name, &e.lang, &e.look))
        .collect();
    assert_eq!(keys, ["a-fr-day", "b-ar-evening", "b-en-day"]);
    assert!(list.shot.iter().all(|e| e.real), "the stand-in is gone");
}

#[test]
fn notes_at_the_top_of_a_list_stay_and_no_half_file_is_left() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    fs::write(dir.path().join(LIST), "# Ours.\n# Stay.\n\n").expect("written");
    open(&dir)
        .put(&entry("a", "en", "day"), b"png")
        .expect("put");
    assert!(
        text(&dir).starts_with("# Ours.\n# Stay.\n\n[[shot]]\n"),
        "{}",
        text(&dir)
    );
    let left = fs::read_dir(dir.path()).expect("the folder").flatten();
    let half = left.filter(|f| f.path().extension().is_some_and(|e| e == HALF));
    assert_eq!(half.count(), 0);
}

#[test]
fn a_list_it_does_not_know_or_a_missing_website_is_refused_before_a_run() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    fs::write(dir.path().join(LIST), "[[shot]]\nname = \"a\"\nnew = 1\n").expect("written");
    assert!(Shelf::open(dir.path(), PICTURES, LIST).is_err());
    let gone = dir.path().join("no-website");
    assert!(
        Shelf::open(&gone, PICTURES, LIST)
            .expect_err("no folder")
            .contains("not there")
    );
}

#[test]
fn a_picture_for_every_language_takes_the_place_of_each_ones_own_and_the_other_way_round() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    let shelf = open(&dir);
    let has = || {
        let (_, list) = shelf.read().expect("reads");
        let files = fs::read_dir(dir.path().join(PICTURES)).expect("the pictures");
        let mut files: Vec<_> = files
            .flatten()
            .map(|f| f.file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        let listed: Vec<_> = list.shot.iter().map(Entry::file).collect();
        assert_eq!(files, listed, "each picture has its line");
        files.join(" ")
    };
    let put = |lang, look| shelf.put(&entry("a", lang, look), b"png").expect("put");
    put("en", "day");
    put("fr", "day");
    put("fr", "evening");
    shelf.put(&entry("b", "en", "day"), b"png").expect("put");
    put(ALL, "day");
    assert_eq!(has(), "a-all-day.png a-fr-evening.png b-en-day.png");
    put("ar", "day");
    assert_eq!(has(), "a-ar-day.png a-fr-evening.png b-en-day.png");
}

#[test]
fn a_shot_of_two_sizes_is_told() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    let shelf = open(&dir);
    let tall = Entry {
        size: [232, 281],
        ..entry("a", "fr", "day")
    };
    let finer = Entry {
        size: [348, 420],
        scale: 3.0,
        ..entry("b", "fr", "day")
    };
    for e in [
        &entry("a", "en", "day"),
        &tall,
        &entry("b", "en", "day"),
        &finer,
    ] {
        shelf.put(e, b"png").expect("put");
    }
    assert_eq!(
        shelf.uneven(["a", "b"].into_iter()),
        Ok(vec!["a".to_string()]),
        "b is as large on the page in both"
    );
    // A stand-in that no run has replaced yet keeps its old size.
    shelf
        .put(
            &Entry {
                real: false,
                ..tall
            },
            b"png",
        )
        .expect("put");
    assert_eq!(shelf.uneven(["a"].into_iter()), Ok(Vec::new()));
}

#[test]
fn a_fraction_of_a_scale_is_written_as_one_and_both_read_back() {
    let dir = TempDir::new("shots-shelf").expect("a folder");
    let shelf = open(&dir);
    let half = Entry {
        scale: 1.625,
        ..entry("a", ALL, "day")
    };
    shelf.put(&half, b"png").expect("put");
    shelf.put(&entry("b", "en", "day"), b"png").expect("put");
    assert!(text(&dir).contains("scale = 1.625\n") && text(&dir).contains("scale = 2\n"));
    let (_, list) = shelf.read().expect("reads");
    assert_eq!(list.shot, [half, entry("b", "en", "day")]);
}
