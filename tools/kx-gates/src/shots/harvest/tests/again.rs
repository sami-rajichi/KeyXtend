//! Tests of the pictures that are cut anew out of what an earlier run kept: only the place on the page may have changed.

use super::*;
use crate::shots::paint::Canvas;
use crate::shots::table::{Crop, Step};

/// The one picture's uncut file in the folder of `fresh`.
const KEPT: &str = "keep/pictures/mouse-menu-open-en-day.png";

/// Cuts the pictures of `set` anew out of what lies in `dir`: why each that cannot be is refused.
fn again(dir: &TempDir, set: &Set) -> Vec<String> {
    set.with(|p| out(dir, true).again(p, &job(set, false), EN))
}

#[test]
fn a_kept_picture_is_cut_anew_as_the_run_cut_it_and_as_its_place_changes() {
    let (dir, mut set) = fresh("menu", "en", &Shows::default());
    stored(&dir, true, &set, EN).expect("stored");
    let shelf = ["pictures/mouse-menu-open-en-day.png", "list.toml"];
    let read = || shelf.map(|f| std::fs::read(dir.path().join(f)).expect("a file"));
    let first = read();
    for file in shelf {
        std::fs::remove_file(dir.path().join(file)).expect("removed");
    }
    assert_eq!(again(&dir, &set), Vec::<String>::new());
    assert!(read() == first, "the same bytes and the same marks");
    let Crop::Page(page) = &mut set.scene.shot[0].crop else {
        panic!("a crop of its own size");
    };
    page.put[1] += 1.0;
    assert_eq!(again(&dir, &set), Vec::<String>::new());
    assert!(read()[0] != first[0], "another place, another picture");
    std::fs::remove_dir_all(dir.path().join("keep/pictures")).expect("removed");
    assert!(again(&dir, &set)[0].contains("mouse-menu-open-en-day.png"));
}

#[test]
fn an_uncut_picture_of_another_size_is_refused() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    stored(&dir, true, &set, EN).expect("stored");
    let other = pngs::whole(&Canvas::new(4, 4, kx_theme::Rgba::WHITE)).expect("a PNG");
    let kept = dir.path().join(KEPT);
    std::fs::write(kept, other).expect("written");
    let why = again(&dir, &set);
    assert!(why[0].contains("4 by 4"), "{why:?}");
}

#[test]
fn a_kept_picture_of_another_scene_place_or_desk_is_refused_by_its_name() {
    let (dir, mut set) = fresh("menu", "en", &Shows::default());
    stored(&dir, true, &set, EN).expect("stored");
    let refused = |why: Vec<String>, what: &str| {
        let named = why.len() == 1 && why[0].contains("mouse-menu-open-en-day.png");
        assert!(named && why[0].contains("taken anew"), "{what}: {why:?}");
    };
    let shot = |p: &Played| out(&dir, true).again(p, &job(&set, false), EN);
    let other = set.with(|p| {
        let mut stands = p.stands.clone();
        stands.percent += 1;
        shot(&Played {
            stands: &stands,
            ..*p
        })
    });
    refused(other, "drawn at another size");
    let other = set.with(|p| {
        let mut desks = p.desks.to_vec();
        desks[0].1.things[0].word.push('s');
        shot(&Played {
            desks: &desks,
            ..*p
        })
    });
    refused(other, "another word on the desk");
    set.scene.steps.push(Step::Still);
    refused(again(&dir, &set), "another step");
}

#[test]
fn a_kept_picture_without_a_stamp_is_still_cut() {
    let (dir, set) = fresh("menu", "en", &Shows::default());
    stored(&dir, true, &set, EN).expect("stored");
    let list = dir.path().join("keep/list.json");
    let text = std::fs::read_to_string(&list).expect("a list");
    let mut all: Value = serde_json::from_str(&text).expect("JSON");
    for line in all["files"].as_array_mut().expect("lines") {
        line.as_object_mut().expect("a line").remove("stamp");
    }
    std::fs::write(&list, all.to_string()).expect("written");
    assert_eq!(again(&dir, &set), Vec::<String>::new());
}
