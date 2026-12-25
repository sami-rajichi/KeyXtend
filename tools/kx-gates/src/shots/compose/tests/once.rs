//! Tests of the pictures that serve every language: nothing in them may be a word or lie on another side in one of them.

use std::path::Path;

use kx_module_api::HostOs;

use super::*;
use crate::shots::letters::{Letters, gdi::Book};
use crate::shots::rig::tests::rig;
use crate::shots::table::{Lang, Shots};
use crate::{board, ftl};

/// Every shipped shot that is taken once, with its scene.
fn all(table: &Shots) -> Vec<(&Scene, &Shot)> {
    let shots = table
        .scene
        .iter()
        .flat_map(|s| s.shot.iter().map(move |shot| (s, shot)));
    shots.filter(|(_, shot)| shot.once).collect()
}

/// `scene` played in `lang`, and where its shot `shot` lies on the screen.
fn from(scene: &Scene, shot: &Shot, lang: &str) -> (Set, Rect) {
    let set = Set::of(scene.clone(), lang, &Shows::default()).expect("a film that counts");
    let cut = set.with(|p| p.framed(shot).expect("a picture").cut.from);
    (set, cut)
}

/// Where the word on the cap `cap` of key `id` lies in `lang`, set in `px` pixels.
fn word(table: &Shots, lang: &Lang, id: &str, (cap, px): (Rect, f64)) -> Rect {
    let word =
        ftl::of(&lang.name, &format!("label.{id}")).expect("a named key, as letters have no name");
    let (font, dir) = (
        &table.font[&lang.font],
        Path::new(env!("CARGO_MANIFEST_DIR")),
    );
    let book = Book::new(
        &dir.join(&font.file),
        &font.family,
        area::whole(px),
        lang.rtl(),
    );
    let (w, h) = book.expect("a font").size(&word).expect("a size");
    let w = w.min(cap.w);
    area::rect(cap.x + (cap.w - w) / 2, cap.y, w, h)
}

#[test]
fn no_word_on_a_key_reaches_into_it_in_any_language() {
    let table = shipped();
    for (scene, shot) in all(&table) {
        let rig = rig(&scene.zoom);
        let (icons, app) = (&rig.set.themes.icons, rig.place.app);
        let system = &icons.system_key[HostOs::Windows.name()];
        assert!(system.len() > 1, "so the system key shows none");
        let (_, cut) = from(scene, shot, &table.lang[0].name);
        let ids = board::ids().expect("the board");
        let worded: Vec<_> = ids
            .iter()
            .filter(|id| !icons.keys.contains_key(*id))
            .collect();
        for look in &table.look {
            let look = &rig.set.themes.find(&look.theme).expect("a theme").look;
            for id in &worded {
                let cap = rig.place.key(id, f64::from(look.gap_px)).expect("a key");
                if area::meet(cap, cut).is_none() {
                    continue;
                }
                let px = f64::from(look.mod_legend_px) * app;
                for lang in &table.lang {
                    let word = area::grown(word(&table, lang, id, (cap, px)), rig.off_by);
                    let what = format!("{}: {id} in {}", shot.name, lang.name);
                    assert_eq!(area::meet(word, cut), None, "{what}: {word:?} in {cut:?}");
                }
            }
        }
    }
}

/// A window as wide as its words stands elsewhere in each language, and a part in it up to a pixel beside.
#[test]
fn it_is_the_same_in_every_language() {
    let table = shipped();
    for (scene, shot) in all(&table) {
        let made = |lang: &Lang| {
            let (set, cut) = from(scene, shot, &lang.name);
            (cut, set.make(&shot.name).expect("a picture").marks)
        };
        let (cut, marks) = made(&table.lang[0]);
        let moves = shot.crop.spot().of_panel();
        for lang in &table.lang {
            let what = format!("{} in {}", shot.name, lang.name);
            let (own, its) = made(lang);
            assert!(
                own == cut || (moves && (own.w, own.h) == (cut.w, cut.h)),
                "{what}: {own:?}"
            );
            let same = |((a, at), (b, was)): (&(String, Rect), &(String, Rect))| {
                a == b && area::close(*at, *was, i32::from(moves))
            };
            let all = its.len() == marks.len() && its.iter().zip(&marks).all(same);
            assert!(all, "{what}: {its:?} and not {marks:?}");
        }
    }
}
