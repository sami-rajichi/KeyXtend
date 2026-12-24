//! Tests of what a played scene leaves in the folders, on the made-up screen.

use kx_test_support::tempdir::TempDir;

use super::*;
use crate::shots::compose::tests::{Set, Shows};
use crate::shots::play::tests::scene;
use crate::shots::table::tests::shipped;

mod again;

const EN: In = In {
    lang: "en",
    look: "day",
};

fn out(dir: &TempDir, keep: bool) -> Out {
    let s = shipped();
    Out {
        shelf: Shelf::open(dir.path(), "pictures", "list.toml").expect("a shelf"),
        keep: keep.then(|| Keep::open(&dir.path().join("keep")).expect("a folder")),
        palette: s.palette,
        rest_ms: s.time.settle_ms,
    }
}

/// An empty folder and the scene `name` on a screen that `shows` it so.
fn fresh(name: &str, lang: &str, shows: &Shows) -> (TempDir, Set) {
    let dir = TempDir::new("shots-harvest").expect("a folder");
    let set = Set::of(scene(name), lang, shows).expect("a film that counts");
    (dir, set)
}

fn job(set: &Set, stills: bool) -> Job<'_> {
    Job {
        scene: &set.scene,
        shots: set.scene.shot.iter().collect(),
        stills: set.scene.still.iter().filter(|_| stills).collect(),
    }
}

/// Stores all that `job` takes from `set` in `dir`.
fn stored(dir: &TempDir, keep: bool, set: &Set, of: In) -> Result<Stored, Miss> {
    let job = job(set, keep);
    set.with(|p| out(dir, keep).store(p, &job, of))
}

/// The files of the folder `dir`.
fn count(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir).expect("a folder").count()
}

#[test]
fn a_scene_fills_the_shelf_and_the_uncut_folder_with_its_film() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    let got = stored(&dir, true, &set, EN).expect("stored");
    assert_eq!((got.lines.len(), got.missed.len()), (1, 0));
    assert_eq!(got.lines[0]["shot"], json!("mouse-menu-open"));
    assert!(
        dir.path()
            .join("pictures/mouse-menu-open-en-day.png")
            .is_file()
    );
    let list = std::fs::read_to_string(dir.path().join("list.toml")).expect("a list");
    assert!(
        list.contains("real = true") && list.contains("burst = ["),
        "{list}"
    );
    assert!(
        list.contains("scale = 2\n"),
        "whole, without a point: {list}"
    );
    let kept = count(&dir.path().join("keep/pictures"));
    assert_eq!(kept, 3, "one shot and two moments, uncut");
    assert!(dir.path().join("keep/films/menu-en-day.png").is_file());
}

#[test]
fn a_picture_taken_once_serves_all_and_its_uncut_one_keeps_its_language() {
    let (dir, set) = fresh("rclick-key", "fr", &Shows::default());
    let of = In { lang: "fr", ..EN };
    let got = stored(&dir, true, &set, of).expect("stored");
    assert_eq!(got.lines[0]["lang"], json!("all"));
    for file in [
        "pictures/mouse-rclick-key-all-day.png",
        "keep/pictures/mouse-rclick-key-fr-day.png",
    ] {
        assert!(dir.path().join(file).is_file(), "{file}");
    }
}

#[test]
fn a_picture_with_soft_edges_ends_in_the_ground_and_keeps_every_colour() {
    let (dir, set) = fresh("bubble", "en", &Shows::default());
    stored(&dir, false, &set, EN).expect("stored");
    let file = dir.path().join("pictures/start-bubble-all-day.png");
    // Only a picture without a palette reads here.
    let got = pngs::read(&std::fs::read(file).expect("a file")).expect("no palette");
    let ground = set.with(|p| p.ground);
    let last = |x: i32, y: i32| {
        let at = got.index(x, y).expect("inside");
        let [b, g, r] = [0, 1, 2].map(|n| got.bgra[at + n]);
        [
            r.abs_diff(ground.r),
            g.abs_diff(ground.g),
            b.abs_diff(ground.b),
        ]
    };
    let across = (0..got.w).flat_map(|x| [last(x, 0), last(x, got.h - 1)]);
    let down = (0..got.h).flat_map(|y| [last(0, y), last(got.w - 1, y)]);
    let off = across.chain(down).flatten().max();
    assert!(off.is_some_and(|off| off <= 5), "{off:?}");
}

#[test]
fn without_a_folder_only_the_shelf_is_filled() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    stored(&dir, false, &set, EN).expect("stored");
    assert!(!dir.path().join("keep").exists());
}

#[test]
fn a_hole_in_the_film_leaves_the_folders_as_they_were() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    let job = job(&set, true);
    let got = set.with(|p| {
        let holed = Played { gap_ms: 1, ..*p };
        out(&dir, true).store(&holed, &job, EN)
    });
    assert!(got.expect_err("a hole").again);
    assert!(!dir.path().join("list.toml").exists());
    assert_eq!(count(&dir.path().join("pictures")), 0);
}

#[test]
fn a_scene_that_failed_leaves_its_last_picture_and_its_whole_film_in_the_uncut_folder_alone() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    let kept = |keep, why: &str| {
        let out = out(&dir, keep);
        set.with(|p| out.failed(p, &set.scene.name, why, EN))
    };
    assert_eq!(kept(false, "no folder"), Ok(None));
    let file = "films/menu-failed-en-day.png";
    for why in ["the first try", "the second"] {
        assert_eq!(kept(true, why), Ok(Some(file.into())));
    }
    let keep = dir.path().join("keep");
    let list = std::fs::read_to_string(keep.join("list.json")).expect("a list");
    let list: Value = serde_json::from_str(&list).expect("JSON");
    let lines = list["files"].as_array().expect("lines");
    assert_eq!(lines.len(), 2, "the next one takes the last one's place");
    assert!(lines.iter().all(|l| l["failed"] == json!("the second")));
    let times = lines[0]["at_ms"].as_array().map(Vec::len);
    let all = set.with(|p| p.film.count());
    assert_eq!((times, lines[0]["file"].as_str()), (Some(all), Some(file)));
    assert!(keep.join("pictures/menu-failed-en-day.png").is_file());
    assert_eq!(count(&dir.path().join("pictures")), 0, "the book gets none");
}

#[test]
fn a_scene_that_passes_after_all_takes_its_failed_files_away() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    let keep = dir.path().join("keep");
    let failed = |of| set.with(|p| out(&dir, true).failed(p, &set.scene.name, "a hole", of));
    let french = In { lang: "fr", ..EN };
    assert!(failed(EN).is_ok() && failed(french).is_ok());
    stored(&dir, true, &set, EN).expect("stored");
    for folder in ["pictures", "films"] {
        let there = |lang| keep.join(format!("{folder}/menu-failed-{lang}-day.png"));
        assert_eq!((there("en").exists(), there("fr").exists()), (false, true));
    }
    let list = std::fs::read_to_string(keep.join("list.json")).expect("a list");
    assert!(!list.contains("menu-failed-en") && list.contains("menu-failed-fr"));
}

#[test]
fn a_failed_file_that_another_program_holds_stays_and_is_told_and_the_scene_counts() {
    use std::os::windows::fs::OpenOptionsExt;
    let (dir, set) = fresh("menu", "en", &Shows::default());
    let keep = dir.path().join("keep");
    let failed = set.with(|p| out(&dir, true).failed(p, &set.scene.name, "a hole", EN));
    let film = failed.expect("kept").expect("a film");
    let alone = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(keep.join(&film));
    let got = stored(&dir, true, &set, EN).expect("stored all the same");
    assert_eq!((got.lines.len(), got.left.len()), (1, 1));
    assert!(got.left[0].starts_with(&film), "{:?}", got.left);
    drop(alone.expect("opens"));
    let list = std::fs::read_to_string(keep.join("list.json")).expect("a list");
    assert!(list.contains(&film), "it still lies there");
    assert!(!list.contains("pictures/menu-failed"), "the other is gone");
    let again = stored(&dir, true, &set, EN).expect("stored");
    assert!(again.left.is_empty() && !keep.join(&film).exists());
}

#[test]
fn a_missed_extra_moment_is_told_and_the_books_pictures_are_stored() {
    // The ring's first quarter ends about 488 ms after the press.
    let hole = Shows {
        hole: Some((450, 530)),
        ..Shows::default()
    };
    let (dir, set) = fresh("ring", "en", &hole);
    let got = stored(&dir, true, &set, EN).expect("stored");
    assert_eq!((got.lines.len(), got.missed.len()), (1, 1));
    assert_eq!(got.missed[0]["still"], json!("ring-quarter"));
    assert!(
        got.missed[0]["why"]
            .as_str()
            .is_some_and(|w| w.contains("within 40 ms"))
    );
}

/// The line of the first picture of the scene `name` in `lang` on a screen that `shows` it so.
fn line_of(name: &str, lang: &str, shows: &Shows) -> Value {
    let (dir, set) = fresh(name, lang, shows);
    let got = stored(&dir, false, &set, In { lang, ..EN });
    got.expect("stored").lines[0].clone()
}

#[test]
fn a_picture_measures_what_it_shows_and_nothing_else() {
    let has = |name: &str| {
        let line = line_of(name, "ar", &Shows::default());
        let there = MEASURED.iter().filter(|what| line.get(**what).is_some());
        let there: Vec<_> = there.copied().collect();
        for what in &there {
            assert_eq!(line[*what]["true"], json!(true), "{name} {what}: {line}");
        }
        there.join(" ")
    };
    assert_eq!(has("ring"), "ring badge pointer");
    assert_eq!(has("menu"), "pointer");
    assert_eq!(has("carry"), "badge pointer");
    assert_eq!(has("text"), "badge pointer beam");
    assert_eq!(has("settings"), "pointer window");
    assert_eq!(has("copies-panel"), "pointer window");
    assert_eq!(has("selected-ask"), "pointer window");
    assert_eq!(has("tray-menu"), "pointer window");
    assert_eq!(has("bubble"), "pointer window");
    assert_eq!(has("wrong-grey"), "pointer", "its label belongs to it");
}

#[test]
fn a_ring_drawn_too_small_and_a_badge_that_nothing_names_are_not_true() {
    let small = |less| {
        let shows = Shows {
            less,
            ..Shows::default()
        };
        line_of("ring", "en", &shows)["ring"]["true"].clone()
    };
    assert_eq!([2, 5].map(small), [json!(true), json!(false)]);
    let mute = Shows {
        mute: true,
        ..Shows::default()
    };
    let line = line_of("ring", "en", &mute);
    assert_eq!(
        (&line["badge"]["true"], &line["badge"]["got"]),
        (&json!(false), &Value::Null)
    );
}

#[test]
fn another_pointer_than_asked_for_is_not_true() {
    let (dir, mut set) = fresh("menu", "en", &Shows::default());
    for look in &mut set.take.looks {
        look.shape = Some(Shape::Other);
    }
    let got = stored(&dir, false, &set, EN).expect("stored");
    assert_eq!(got.lines[0]["pointer"]["true"], json!(false));
}

#[test]
fn a_window_of_the_app_in_another_place_is_not_true() {
    let moved = |name| {
        let (dir, mut set) = fresh(name, "en", &Shows::default());
        for look in &mut set.take.looks {
            for window in &mut look.windows {
                *window = super::area::moved(*window, 9, 0);
            }
        }
        stored(&dir, false, &set, EN)
    };
    let menu = moved("tray-menu").expect_err("it is marked whole");
    assert!(menu.why.contains("the mark menu is not on the screen"));
    for name in ["settings", "selected-ask", "bubble"] {
        let lines = moved(name).expect("stored").lines;
        let told: Vec<_> = lines.iter().map(|l| &l["window"]["true"]).collect();
        assert!(told.iter().all(|t| **t == json!(false)), "{name}: {told:?}");
    }
}
