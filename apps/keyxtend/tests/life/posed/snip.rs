//! Snip's windows of the copy that is filmed: each page that a pose names shows as `booksnip.js` has it, over ground that
//! lies beside the poses, while the real module is off.

use super::{Film, Kept, book};
use serde_json::Value;
use std::fs;
use toml::Table;

/// The pages, and the tool's scenes with the boxes that they lie over, each as its own test holds it.
const PAGES: &str = include_str!("../../../../../crates/kx-ui/qmltest/fixtures/booksnip.js");
const SCENES: &str = include_str!("../../../../../tools/kx-gates/kx-gates-shots-snip.toml");
/// How the tool calls a view before its page's name, and the page whose cover only the tool knows the place of.
const VIEW: &str = "snip-";
const COVER: &str = "cover";
/// The ground's file, and the bytes of one of its pixels.
const GROUND: &str = "ground.raw";
const PIXEL: usize = 4;

/// The page `name` over `scene`'s box at the screen's corner, one pixel to a unit, as the picture tool writes one.
fn text(number: u32, name: &str, scene: &Table) -> String {
    let (snap, size) = (&scene["snap"], &scene["box"]["size"]);
    let editor = snap.get("editor");
    let editor = editor.map_or_else(String::new, |at| format!("editor = {at}\n"));
    format!(
        "number = {number}\n[snip]\nshows = \"{name}\"\npicture = \"{GROUND}\"\ndpi = 96\n\
         screen = [0, 0, {}, {}]\npart = {}\n{editor}",
        size[0], size[1], snap["part"]
    )
}

/// What one sees of `view`, without what names a picture or a round of this one run.
fn seen(view: &Value) -> Value {
    let mut view = view.clone();
    if let Some(all) = view.as_object_mut() {
        all.remove("round");
    }
    let frozen = view["frozen"].as_array_mut().into_iter().flatten();
    for all in frozen.filter_map(Value::as_object_mut) {
        all.remove("src");
    }
    if let Some(all) = view.get_mut("edit").and_then(Value::as_object_mut) {
        all.remove("src");
    }
    view
}

/// Goes through the pages as the tool's scenes do; the last one goes with the next pose.
pub fn pages(film: &mut Film) {
    let shown: Kept = |hub| hub.snip_json().to_string();
    let (all, want): (Table, Value) = (SCENES.parse().unwrap(), book(PAGES));
    let scenes = all["scene"].as_array().unwrap().iter();
    for scene in scenes.filter_map(|s| s.as_table().filter(|s| s.contains_key("snap"))) {
        let steps = scene["steps"].as_array().unwrap().iter();
        let views = steps.filter_map(|s| s.get("until")?.get("view")?.as_str());
        let side = |n: usize| usize::try_from(scene["box"]["size"][n].as_integer().unwrap());
        let ground = vec![0; side(0).unwrap() * side(1).unwrap() * PIXEL];
        fs::write(film.file.with_file_name(GROUND), ground).unwrap();
        for name in views.map(|v| v.strip_prefix(VIEW).unwrap()) {
            if name == COVER {
                continue;
            }
            film.number += 1;
            fs::write(&film.file, text(film.number, name, scene)).unwrap();
            let want = seen(&want[name]["view"]);
            film.until(shown, &format!("{name}\n{want}\n"), |now| seen(now) == want);
        }
    }
    film.pose("saved", "");
    film.until(shown, "nothing", |now| {
        now["stage"] == "idle" && now["panel"].is_null()
    });
}
