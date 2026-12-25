//! What the test build shows where words decide how things lie: the chips over the keys, a page of tiles, the panels with
//! the made-up lists. kx-ui's own Qt Quick tests measure each such view as the product draws it (the five
//! `tst_shown*.qml` in `crates/kx-ui/qmltest`) and hold the files read here to it. The rehearsal takes its places
//! from there, and a run waits until the screen says the same.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use kx_module_api::ports::Rect;
use serde::Deserialize;

use super::area::{self, whole};
use super::table::{Aside, Free, Spot};

mod host;
mod names;
pub mod read;

pub use host::Host;
pub use names::name;
use names::{named, spot};
pub use read::Read;

/// The measured views, and what stands before and after them in each file.
const FILES: [&str; 5] = [
    include_str!("../../../../crates/kx-ui/qmltest/fixtures/shown.js"),
    include_str!("../../../../crates/kx-ui/qmltest/fixtures/shownbeside.js"),
    include_str!("../../../../crates/kx-ui/qmltest/fixtures/shownpanels.js"),
    include_str!("../../../../crates/kx-ui/qmltest/fixtures/shownvoice.js"),
    include_str!("../../../../crates/kx-ui/qmltest/fixtures/shownsnip.js"),
];
const STARTS: &str = "var views = ";
const ENDS: &str = ";";
/// The ids of the chips of words, before their number.
const CHIP: &str = "words.chip-";
/// The bubble, whose click brings the keyboard back.
pub const BUBBLE: &str = "bar.bubble";
/// The keys that close the menu of the words, or end its Forget.
pub const CLOSE: [&str; 2] = ["words.menu-cancel", "words.cancel"];
/// The key that ends the question of the clipboard history, whose panel then shows its list again.
pub const NO: &str = "clip.no";
/// It, then the keys that close a panel over the keyboard.
pub const SHUT: [&str; 3] = [NO, "clip.close", "fill.close"];

/// A box in app units from its window's corner: left, top, width, height.
pub type Units = [f64; 4];

/// One view in one look and language.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// Its window.
    pub on: Host,
    /// That window's width and height, where it is as large as what it holds.
    #[serde(default)]
    pub size: Option<[f64; 2]>,
    /// The width and height that the dictation bar keeps free for itself, by which the Voice panel stands.
    #[serde(default)]
    pub room: Option<[f64; 2]>,
    /// The corner of a window of Snip, from the corner of the scene's box.
    #[serde(default)]
    pub at: Option<[f64; 2]>,
    /// The frozen picture of that box lies under it.
    #[serde(default)]
    pub still: bool,
    /// Its parts by their UI Automation ids, or by the names above.
    parts: BTreeMap<String, Units>,
    /// What a chip, a tile, a button beside the pager or a panel's row is called.
    says: BTreeMap<String, String>,
    /// Where its words lie.
    pub words: Vec<Units>,
}

/// Every view by its name, its look as theme and mode, and its language, with a space between them.
type Views = BTreeMap<String, View>;

/// Them, or why their file does not read.
static VIEWS: LazyLock<Result<Views, String>> = LazyLock::new(|| {
    let mut all = Views::new();
    for file in FILES {
        let (_, text) = file
            .split_once(STARTS)
            .ok_or("the measured views do not begin")?;
        let text = text.trim_end().trim_end_matches(ENDS);
        let some: Views =
            serde_json::from_str(text).map_err(|e| format!("the measured views: {e}"))?;
        all.extend(some);
    }
    Ok(all)
});

/// Every view.
fn views() -> Result<&'static Views, String> {
    VIEWS.as_ref().map_err(Clone::clone)
}

/// The view `name` as the look `dress`, a theme and its mode, shows it in the language `lang`.
pub fn view(name: &str, dress: (&str, &str), lang: &str) -> Result<&'static View, String> {
    let full = format!("{name} {}-{} {lang}", dress.0, dress.1);
    let of = views()?.get(&full);
    of.ok_or_else(|| format!("nobody measured the view {full:?}"))
}

/// The view `name` in the language `lang` in every look, by the look's name.
pub fn every(name: &str, lang: &str) -> Vec<(&'static str, &'static View)> {
    let of = |full: &str| {
        let own = full.strip_prefix(name).and_then(|s| s.strip_suffix(lang));
        own.is_some_and(|look| look.starts_with(' ') && look.ends_with(' '))
    };
    let all = views().into_iter().flatten();
    all.filter(|(full, _)| of(full))
        .map(|(full, view)| (full.as_str(), view))
        .collect()
}

/// The view `name` was measured.
pub fn known(name: &str) -> Result<bool, String> {
    let mut names = views()?.keys().filter_map(|k| k.split(' ').next());
    Ok(names.any(|have| have == name))
}

/// The ids of every part of the keyboard that only such a view shows, and the bubble's, which stands for it.
pub fn keys() -> Result<Vec<String>, String> {
    let own = |on: Host| matches!(on, Host::Keyboard | Host::Bubble);
    let own = views()?.values().filter(|v| own(v.on));
    let mut ids: Vec<String> = own.flat_map(|v| v.parts.keys().cloned()).collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// A window that comes up by itself has the part `id` in some view.
pub fn popped(id: &str) -> Result<bool, String> {
    let mut own = views()?.values().filter(|v| v.on.pops());
    Ok(own.any(|v| v.parts.contains_key(id)))
}

/// Some view has the part `id`.
pub fn shows(id: &str) -> Result<bool, String> {
    Ok(views()?.values().any(|v| v.parts.contains_key(id)))
}

/// Some view has the part `id`, and no word lies in it in any: its sign serves every language.
pub fn bare(id: &str) -> Result<bool, String> {
    let mut parts = views()?.values().filter_map(|v| Some((v, v.part(id)?)));
    let mut shows = false;
    let bare = parts.all(|(view, at)| {
        shows = true;
        !view.words.iter().any(|word| meets(*word, at))
    });
    Ok(shows && bare)
}

/// The boxes `a` and `b` share some ground.
fn meets(a: Units, b: Units) -> bool {
    let on = |n: usize| a[n] < b[n] + b[n + 2] && b[n] < a[n] + a[n + 2];
    on(0) && on(1)
}

/// The box of the thing `row` at `row_at` on the screen, moved and as large as the box `at` beside it in a view, at
/// `scale` pixels to a unit.
fn moved(at: Units, row: Units, row_at: Rect, scale: f64) -> Rect {
    let px = |units: f64| whole(units * scale);
    let (x, y) = (row_at.x + px(at[0] - row[0]), row_at.y + px(at[1] - row[1]));
    area::rect(x, y, px(at[2]), px(at[3]))
}

impl View {
    /// Where its window stands by the scene's box `area`, at `app` pixels to a unit; none for one that goes by something
    /// else.
    pub fn over(&self, area: Rect, app: f64) -> Option<Rect> {
        let ([x, y], [w, h]) = (self.at?, self.size?);
        let [x, y, w, h] = [x, y, w, h].map(|v| whole(v * app));
        Some(area::moved(area::rect(x, y, w, h), area.x, area.y))
    }

    /// The part `id`.
    pub fn part(&self, id: &str) -> Option<Units> {
        self.parts.get(id).copied()
    }

    /// The parts that `spot` names; none when one is missing or it names something else.
    pub fn named(&self, spot: &Spot) -> Option<Vec<Units>> {
        named(spot, |name| self.part(name))
    }

    /// What a reader hears for `spot`, one of its parts; empty where that is not its own.
    pub fn called(&self, spot: &Spot) -> String {
        let own = match spot {
            Spot::Part(id) => Some(id.clone()),
            _ => name(spot),
        };
        let says = own.and_then(|own| self.says.get(&own));
        says.cloned().unwrap_or_default()
    }

    /// The words that belong to the row `id` itself, from above: not what stands in its first `lead` units or in one of its
    /// buttons, which come last.
    fn row_words(&self, id: &str, lead: f64) -> Option<(Units, Vec<Units>, Vec<Units>)> {
        let row = self.part(id)?;
        let within = |a: &Units, b: &Units| {
            let ends = |n: usize| a[n] >= b[n] && a[n] + a[n + 2] <= b[n] + b[n + 2];
            ends(0) && ends(1)
        };
        let others = self.parts.iter().filter(|(name, _)| *name != id);
        let buttons: Vec<Units> = others
            .map(|(_, p)| *p)
            .filter(|p| within(p, &row))
            .collect();
        let own = |w: &&Units| {
            let apart = !buttons.iter().any(|b| within(w, b));
            within(w, &row) && apart && w[0] + w[2] > row[0] + lead
        };
        let mut words: Vec<Units> = self.words.iter().filter(own).copied().collect();
        words.sort_by(|a, b| a[1].total_cmp(&b[1]));
        Some((row, words, buttons))
    }

    /// The room that the words of `free`'s row leave free up to its buttons, on their wider side, `aside` from them: where
    /// that row lies at `row_at` on the screen, at `scale` pixels to a unit. None when the row or its line does not show.
    pub fn free(&self, free: &Free, aside: &Aside, row_at: Rect, scale: f64) -> Option<Rect> {
        let (row, mut lines, buttons) = self.row_words(&free.of, aside.lead)?;
        if let Some(n) = free.line {
            lines = vec![*lines.get(n)?];
        }
        let left = lines.iter().map(|w| w[0]).reduce(f64::min)?;
        let right = lines.iter().map(|w| w[0] + w[2]).reduce(f64::max)?;
        let (top, high) = free
            .line
            .map_or((row[1], row[3]), |_| (lines[0][1], lines[0][3]));
        let ends = buttons.iter().map(|b| b[0] + b[2]).filter(|x| *x <= left);
        let starts = ends.fold(row[0] + aside.lead, f64::max);
        let begins = buttons.iter().map(|b| b[0]).filter(|x| *x >= right);
        let stops = begins.fold(row[0] + row[2], f64::min);
        let (before, after) = (left - aside.free - starts, stops - right - aside.free);
        let most = free.wide.map_or(f64::INFINITY, f64::from);
        let at = if after >= before {
            [right + aside.free, top, after.min(most), high]
        } else {
            let wide = before.min(most);
            [left - aside.free - wide, top, wide, high]
        };
        (at[2] > 0.0).then(|| moved(at, row, row_at, scale))
    }

    /// Why the screen does not show this view, as `of` reads a part of it or its window; none once it does, each that has a
    /// name with that one, and no chip more.
    pub fn misses(&self, of: impl Fn(&Spot) -> Option<Read>) -> Option<String> {
        let read = |name: &str| of(&spot(name)?);
        let window = self.on.title().filter(|_| self.on.pops());
        if let Some(title) = window.filter(|title| of(&Spot::Window((*title).into())).is_none()) {
            return Some(format!("{title} does not show"));
        }
        // What only the view knows the place of, nobody can read.
        let drawn = |id: &&String| matches!(spot(id), Some(Spot::Drawn(_)));
        for id in self.parts.keys().filter(|id| !drawn(id)) {
            let Some((_, name)) = read(id) else {
                return Some(format!("{id} does not show"));
            };
            if let Some(want) = self.says.get(id).filter(|want| **want != name) {
                return Some(format!("{id} says {name:?} and not {want:?}"));
            }
        }
        let chips = self.parts.keys().filter(|id| id.starts_with(CHIP)).count();
        let more = read(&format!("{CHIP}{chips}")).filter(|_| chips > 0);
        more.map(|(_, name)| format!("one more chip shows: {name:?}"))
    }
}

#[cfg(test)]
mod tests;
