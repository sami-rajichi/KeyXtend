//! Where the tool foretells the test build's windows on a common screen, written for the app's own test
//! (`apps/keyxtend/tests/life/stands.rs`), which asks the product where it puts them.

use std::path::Path;

use kx_test_support::golden::assert_golden;
use kx_theme::Themes;
use serde::Serialize;

use super::*;
use crate::shots::rig::Rig;
use crate::shots::rig::tests::rig;
use crate::shots::shown::{self, Host};
use crate::shots::table::{Scene, Step, Until, Zoom, tests::shipped};

/// A window that comes up by itself.
#[derive(Debug, Serialize, PartialEq)]
struct Pop {
    /// Its kind, by its title's key.
    on: &'static str,
    /// Its width and height in units, at the keyboard's size 1.
    size: [f64; 2],
    at: [i32; 2],
    /// The text that the strip goes by.
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<[i32; 4]>,
    /// The width and height that the bar under the Voice panel may grow to.
    #[serde(skip_serializing_if = "Option::is_none")]
    room: Option<[f64; 2]>,
}

/// What stands where in one zoom.
#[derive(Serialize)]
struct Stand {
    zoom: String,
    /// The work area and its dots per inch, how large the test build is drawn, and what it hears then.
    screen: [i32; 4],
    dpi: u32,
    percent: u32,
    heard: u32,
    past: [i32; 2],
    /// The keyboard's window, its size, whether it has its side block, and how far its corner hangs over at size 1.
    keyboard: [i32; 4],
    size: f64,
    side: bool,
    over: f64,
    /// The size of Settings in units and its corner.
    #[serde(skip_serializing_if = "Option::is_none")]
    settings: Option<([f64; 2], [i32; 2])>,
    pop: Vec<Pop>,
}

/// `r` as the file has it.
fn sides(r: Rect) -> [i32; 4] {
    [r.x, r.y, r.w, r.h]
}

/// The names of the measured views that `scene` waits for.
fn views(scene: &Scene) -> impl Iterator<Item = &String> {
    scene.steps.iter().filter_map(|step| match step {
        Step::Until(Until::View(name)) => Some(name),
        _ => None,
    })
}

/// Each size and place of a window that comes up by itself in the scenes of `zoom`, once.
fn pops(rig: &Rig, zoom: &Zoom) -> Vec<Pop> {
    let (table, mut all) = (rig.set.table, Vec::new());
    for scene in table.scene.iter().filter(|s| s.zoom == zoom.name) {
        for lang in table
            .lang
            .iter()
            .take(if scene.once() { 1 } else { table.lang.len() })
        {
            let book = rig.book(lang).expect("a font");
            let (desk, _) = rig.desk(scene, lang, &book).expect("a desk");
            for (look, name) in table
                .look
                .iter()
                .flat_map(|l| views(scene).map(move |v| (l, v)))
            {
                let view = shown::view(name, zoom.dress(look), &lang.name).expect("measured");
                // A label is placed by Qt alone, which counts in units, and Snip's windows by the part that is taken.
                let own = view.on.pops() && view.on != Host::Tip && !view.on.snaps();
                let Some(size) = view.size.filter(|_| own) else {
                    continue;
                };
                let by = rig.place.by(view, scene, &desk);
                let at = rig.place.popped(view.on, size, by).expect("it fits");
                let pop = Pop {
                    on: view.on.title().expect("it has one"),
                    size,
                    at: [at.x, at.y],
                    by: by
                        .filter(|_| [Host::Strip, Host::Menu].contains(&view.on))
                        .map(sides),
                    room: view.room,
                };
                if !all.contains(&pop) {
                    all.push(pop);
                }
            }
        }
    }
    all
}

/// What stands where in `zoom`, its keyboard's corner hanging `over` units past its plate.
fn stand(zoom: &Zoom, over: f64) -> Stand {
    let rig = rig(&zoom.name);
    let (place, screen) = (&rig.place, rig.set.screen);
    let window = place.settings.as_ref();
    Stand {
        zoom: zoom.name.clone(),
        screen: sides(screen.work),
        dpi: screen.dpi,
        percent: place.percent,
        heard: place.heard().dpi,
        past: place.past().unwrap_or_default(),
        keyboard: sides(place.keyboard),
        size: place.size,
        side: zoom.side,
        over,
        settings: window.map(|w| (w.size, [w.at.x, w.at.y])),
        pop: pops(rig, zoom),
    }
}

#[test]
fn what_the_tool_foretells_is_written_for_the_apps_own_test() {
    let themes = Themes::shipped().expect("themes");
    let over = f64::from(themes.shape.extra.corner_px[0]) / 2.0;
    let all: Vec<Stand> = shipped().zoom.iter().map(|z| stand(z, over)).collect();
    let mut file = toml::Table::new();
    let all = toml::Value::try_from(all).expect("it writes");
    file.insert("stand".into(), all);
    let to = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/stands.toml");
    assert_golden(to, &file.to_string());
}
