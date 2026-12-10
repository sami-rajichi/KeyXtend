//! `g7 keyxtend`, G7 on the Settings window (roadmap G7, ADR-0020): Settings is read in `[g7] base` and then in
//! `[g7] lang`, where the word is typed, and its parts and the typed ink must keep their places while the caret stops
//! only between letters.
//! Every path leaves the field without saving, closes Settings and puts the owner's layout back.
#![cfg(windows)]

use kx_module_api::ports::LayoutId;
use serde_json::{Value, json};
use windows::Win32::Foundation::RECT;

use crate::g8lang::{Own, said, switched};
use crate::p13cfg::{G7, Move};

mod caret;
mod ink;
mod judge;
mod places;
mod shift;
mod spell;
mod win;

use ink::Grid;
use judge::judge;

pub use win::run;

/// Each visit in order: false reads Settings in `[g7] base`; true reads it in `[g7] lang` and types there.
pub const TYPES: [bool; 2] = [false, true];
/// Layout switches: one before each visit, and the owner's put back.
pub const SWITCHES: usize = TYPES.len() + 1;
/// What a result or an error says when the owner's saved settings differ after the run.
const CHANGED: &str = "the owner's saved settings changed: check them in Settings";
/// What it says when they could not be read after the run.
const UNREAD: &str = "could not read the saved settings after the run";
/// Why nothing was typed when Settings types in another layout than `[g7] lang`'s.
const OTHER_LAYOUT: &str =
    "Settings does not type in g7.lang's layout, so G7 typed nothing; Windows may set one per app";

/// The Settings window G7 works through: UI Automation and the keyboard's keys on Windows, a fake in tests.
pub trait Settings {
    /// An open Settings window.
    type Win: Copy;
    /// Opens Settings with a click on the keyboard's Settings key and waits for its window.
    fn open(&self) -> Result<Self::Win, String>;
    /// Closes a Settings window that showed too late for `open`, if one did.
    fn close_late(&self);
    /// Waits until `w`'s texts read right to left when `rtl`, else left to right.
    fn reads(&self, w: Self::Win, rtl: bool) -> Result<(), String>;
    /// Waits up to `[g7] page_ms` for part `id` of `w` to show on the page drawn now; whether it did.
    fn found(&self, w: Self::Win, id: &str) -> bool;
    /// Waits for part `id` of `w` to show, then presses it, unless the mouse guard stopped the gate.
    fn press(&self, w: Self::Win, id: &str) -> Result<(), String>;
    /// Whether part `id` of `w` shows now.
    fn shows(&self, w: Self::Win, id: &str) -> bool;
    /// Waits for part `id` of `w` to show, or to go when not `shown`.
    fn wait(&self, w: Self::Win, id: &str, shown: bool) -> Result<(), String>;
    /// The boxes of parts `ids` of `w`, in order, each from `w`'s top-left corner; none for a part not found.
    fn boxes(&self, w: Self::Win, ids: &[String]) -> Result<Vec<Option<RECT>>, String>;
    /// The DPI `w` is drawn at.
    fn dpi(&self, w: Self::Win) -> u32;
    /// The layout `w` types in.
    fn layout(&self, w: Self::Win) -> Option<LayoutId>;
    /// Types `word` in `layout` into field `field` of `w` with the keyboard's keys; whether the field then holds it.
    fn type_word(
        &self,
        w: Self::Win,
        field: &str,
        word: &str,
        layout: LayoutId,
    ) -> Result<bool, String>;
    /// Presses caret key `key` while `w` is in front, then reads where the caret is in `field`, in UTF-16 units.
    fn caret(&self, w: Self::Win, field: &str, key: Move) -> Result<usize, String>;
    /// A picture of field `field` of `w` as it shows now, kept in memory only.
    fn grab(&self, w: Self::Win, field: &str) -> Result<Grid, String>;
    /// Presses part `id` of `w`, also after the mouse guard's stop, as a put-back does.
    fn restore(&self, w: Self::Win, id: &str) -> Result<(), String>;
    /// Closes `w`, also after the mouse guard's stop, and waits for it to go.
    fn close(&self, w: Self::Win) -> Result<(), String>;
    /// The owner's settings as the running copy saved them; none when every value is a default.
    fn saved(&self) -> Result<Option<toml::Table>, String>;
}

/// What typing in the field found: whether it held the word, the caret after each caret key, and where its ink sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    /// The field held the word.
    pub held: bool,
    /// The caret after each of `[g7] keys`, in UTF-16 units.
    pub caret: Vec<usize>,
    /// The ink's gaps to the field's designed start edge and its other edge, in pixels, or why there are none.
    pub place: Result<[usize; 2], String>,
}

/// What one visit to the field found: the boxes of `[g7] places`, the window's DPI, and what typing found.
#[derive(Debug, Clone, PartialEq)]
pub struct Visit {
    /// Each place's box from the window's corner; none for a place not found.
    pub boxes: Vec<Option<RECT>>,
    /// The DPI Settings was drawn at.
    pub dpi: u32,
    /// What typing found; none on a visit that only reads.
    pub typed: Option<Typed>,
}

/// Runs G7 through `own`'s target-windows and Settings `s`, a visit in layout `base` and one in `lang` that types, as
/// `TYPES` orders them. The owner's layout comes back, even on a panic, and the saved settings are compared unless one
/// cut the run short.
pub fn gate<O: Own, S: Settings>(
    own: &O,
    s: &S,
    g: &G7,
    [base, lang]: [LayoutId; 2],
) -> Result<Value, String> {
    let layout = |types: bool| if types { lang } else { base };
    let before = s.saved()?;
    let (mut back, w) = switched(own, layout(TYPES[0]))?;
    let got = visits(own, s, &w, g, &layout);
    own.close(w);
    let (_, came) = back.now();
    let after = s.saved();
    let kept = after.as_ref().ok().map(|now| *now == before);
    let note = match after {
        Err(e) => Some(format!("{UNREAD}: {e}")),
        Ok(_) => (kept == Some(false)).then(|| CHANGED.to_owned()),
    };
    let got = got.map_err(|e| joined(&[Some(e), Some(said(came).to_owned()), note.clone()]))?;
    let mut v = judge(g, &got);
    v["layout_back"] = json!(came);
    v["settings_kept"] = json!(kept);
    if let Some(note) = note {
        v["settings_note"] = json!(note);
    }
    if !(came && kept == Some(true)) {
        v["pass"] = json!(false);
    }
    Ok(v)
}

/// Each visit `TYPES` orders, the first in the layout `switched` left, each later one after bringing `w` to the front
/// and switching it to that visit's `layout`.
fn visits<O: Own, S: Settings>(
    own: &O,
    s: &S,
    w: &O::Window,
    g: &G7,
    layout: &dyn Fn(bool) -> LayoutId,
) -> Result<Vec<Visit>, String> {
    let mut got = Vec::with_capacity(TYPES.len());
    for (i, &types) in TYPES.iter().enumerate() {
        if i > 0 {
            own.front(w)?;
            own.ask(w, layout(types))?;
        }
        got.push(visit(s, g, types.then(|| layout(types)))?);
    }
    Ok(got)
}

/// An open Settings window left once, at the latest when dropped, so a visit that breaks or panics leaves no typed
/// text and no window behind.
struct Open<'a, S: Settings> {
    s: &'a S,
    w: S::Win,
    g: &'a G7,
    done: bool,
}

impl<S: Settings> Open<'_, S> {
    /// Leaves now.
    fn leave(&mut self) -> Result<(), String> {
        self.done = true;
        leave(self.s, self.w, self.g)
    }
}

impl<S: Settings> Drop for Open<'_, S> {
    fn drop(&mut self) {
        if !self.done {
            let _ = leave(self.s, self.w, self.g);
        }
    }
}

/// Opens Settings and, once it reads its way, goes to the field and reads the places, typing in `typing`'s layout
/// when given; it leaves the field and closes Settings however the visit ends.
fn visit<S: Settings>(s: &S, g: &G7, typing: Option<LayoutId>) -> Result<Visit, String> {
    let w = s.open().inspect_err(|_| s.close_late())?;
    let mut open = Open {
        s,
        w,
        g,
        done: false,
    };
    let got = inside(s, w, g, typing);
    match (got, open.leave()) {
        (Ok(v), Ok(())) => Ok(v),
        (got, left) => Err(joined(&[got.err(), left.err()])),
    }
}

/// The errors in `all`, joined in order.
fn joined(all: &[Option<String>]) -> String {
    let each = all.iter().flatten().map(String::as_str);
    each.collect::<Vec<_>>().join("; ")
}

/// The steps of a visit inside open window `w`.
fn inside<S: Settings>(
    s: &S,
    w: S::Win,
    g: &G7,
    typing: Option<LayoutId>,
) -> Result<Visit, String> {
    s.reads(w, typing.is_some())?;
    for id in &g.path {
        reach(s, w, g, id)?;
        s.press(w, id)?;
    }
    s.wait(w, &g.field, true)?;
    let boxes = s.boxes(w, &g.places)?;
    let typed = typing.map(|l| type_in(s, w, g, l)).transpose()?;
    Ok(Visit {
        boxes,
        dpi: s.dpi(w),
        typed,
    })
}

/// Finds part `id` on `w`'s pages, turning on with `[g7] next` while it does not show, through `[g7] pages` at most.
fn reach<S: Settings>(s: &S, w: S::Win, g: &G7, id: &str) -> Result<(), String> {
    for page in 1..g.pages {
        if s.found(w, id) {
            return Ok(());
        }
        let missing = |e| format!("{id} was not on page {page}, and {e}");
        s.press(w, &g.next).map_err(missing)?;
    }
    s.wait(w, id, true)
        .map_err(|e| format!("{e}, after looking through {} pages", g.pages))
}

/// Types the word in `layout` once Settings types in it, presses each caret key and reads the caret, then reads where
/// the field's ink sits.
fn type_in<S: Settings>(s: &S, w: S::Win, g: &G7, layout: LayoutId) -> Result<Typed, String> {
    if s.layout(w) != Some(layout) {
        return Err(OTHER_LAYOUT.into());
    }
    let held = s.type_word(w, &g.field, &g.word, layout)?;
    let caret = g.keys.iter().map(|&k| s.caret(w, &g.field, k));
    let caret = caret.collect::<Result<_, _>>()?;
    let grid = s.grab(w, &g.field)?;
    Ok(Typed {
        held,
        caret,
        place: ink::gaps(&grid, ink::look(g, s.dpi(w)), g.field_start),
    })
}

/// Leaves the field by `[g7] cancel` while it shows, waits for it to go, and closes Settings; each step goes even when
/// one before it failed.
fn leave<S: Settings>(s: &S, w: S::Win, g: &G7) -> Result<(), String> {
    let mut errors = Vec::new();
    if s.shows(w, &g.field) {
        errors.extend(g.cancel.iter().filter_map(|id| s.restore(w, id).err()));
        errors.extend(s.wait(w, &g.field, false).err());
    }
    errors.extend(s.close(w).err());
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

#[cfg(test)]
mod tests;
