//! Arrange shortcuts (edge 10): its tiles are the shortcuts the keyboard knows that the saved pages list, in order,
//! as many a page as the theme's grid holds; a click ticks and numbers one, Clear drops the ticks, and
//! Save order writes the ticked first, each page keeping its count. The keyboard shows the new order as it restarts.

use super::acts::Act;
use super::pages::{self, Opened};
use super::rows::{Cx, shown_values};
use super::{Spot, State};
use crate::I18n;
use crate::hub::Hub;
use crate::i18n::keys::{SET_ARRANGE_LINE, SET_ARRANGE_SAVED, SET_CLEAR};
use kx_module_api::page::SubPage;
use kx_module_api::ports::{FaceShortcut, OwnerSection};
use serde::Serialize;
use std::ops::Range;
use toml::Value;

/// Arrange shortcuts as the window draws it: the line over the tiles, the page's tiles, and the footer's Clear and Save
/// order.
#[derive(Serialize)]
pub(super) struct ArrangeView {
    line: String,
    saved: bool,
    tiles: Vec<Tile>,
    clear: Foot,
    save: Foot,
}

/// A tile: its shortcut's id, name and icon, its tick's number, and its name for readers.
#[derive(Serialize)]
struct Tile {
    id: String,
    name: String,
    icon: String,
    number: Option<usize>,
    label: String,
}

/// A footer action: its name, and whether it may act.
#[derive(Serialize)]
struct Foot {
    name: String,
    on: bool,
}

/// The shortcut pages the row `opened` names, as saved with the changes that wait; none when they do not read. A
/// shortcut no page lists stays off.
fn saved(owners: &[OwnerSection], s: &State, opened: &Opened) -> Vec<Vec<String>> {
    let found = pages::find(owners, opened.owner.as_str(), &opened.key);
    let values = found.map(|p| shown_values(p, &s.pending.over(opened.owner)));
    let value = values.and_then(|v| v.get(&opened.key).cloned());
    value.and_then(|v| v.try_into().ok()).unwrap_or_default()
}

/// The `known` shortcuts in the order of `pages`, each once; an id the keyboard does not know is skipped.
fn ordered<'a>(pages: &[Vec<String>], known: &'a [FaceShortcut]) -> Vec<&'a FaceShortcut> {
    let mut tiles: Vec<&FaceShortcut> = Vec::new();
    for id in pages.iter().flatten() {
        let found = known.iter().find(|k| k.id.as_str() == id);
        if let Some(k) = found.filter(|k| !tiles.iter().any(|t| t.id == k.id)) {
            tiles.push(k);
        }
    }
    tiles
}

/// The open Arrange page, if `spot` shows it.
fn open(spot: &Spot) -> Option<&Opened> {
    spot.sub.as_ref().filter(|o| o.sub == SubPage::Arrange)
}

/// How many tiles the Arrange page at `spot` shows; none on any other page.
pub(super) fn count(owners: &[OwnerSection], s: &State, known: &[FaceShortcut]) -> usize {
    open(&s.spot).map_or(0, |o| ordered(&saved(owners, s, o), known).len())
}

/// The Arrange page at `s.spot` with the tiles in range `on`; none on any other page.
pub(super) fn view(
    cx: &Cx<'_>,
    owners: &[OwnerSection],
    s: &State,
    on: Range<usize>,
) -> Option<ArrangeView> {
    let opened = open(&s.spot)?;
    let pages = saved(owners, s, opened);
    let all = ordered(&pages, cx.known);
    let shown = all.get(on).unwrap_or_default();
    let tiles: Vec<Tile> = shown
        .iter()
        .map(|k| tile(cx.t, k, s.ticks.number(&k.id.as_str().to_owned())))
        .collect();
    let n = s.ticks.count();
    let can = s.ticks.can_save() && !pages::newer(owners, opened.owner);
    let t = cx.t;
    Some(ArrangeView {
        line: t.text(if s.saved {
            SET_ARRANGE_SAVED
        } else {
            SET_ARRANGE_LINE
        }),
        saved: s.saved,
        tiles,
        clear: Foot {
            name: t.text(SET_CLEAR),
            on: can,
        },
        save: Foot {
            name: t.set_save_order(n),
            on: can,
        },
    })
}

/// Shortcut `k`'s tile in `t`'s words, ticked as `number`.
fn tile(t: &I18n, k: &FaceShortcut, number: Option<usize>) -> Tile {
    let name = t.text(&k.name);
    let label = number.map_or_else(|| name.clone(), |n| t.set_ticked(&name, n));
    Tile {
        id: k.id.as_str().to_owned(),
        icon: k.icon.clone(),
        number,
        label,
        name,
    }
}

impl Hub {
    /// The shortcuts the keyboard knows, in its order; none while no face is attached.
    pub(super) fn shortcuts(&self) -> Vec<FaceShortcut> {
        let face = self.lock().face.clone();
        face.map(|f| f.shortcuts()).unwrap_or_default()
    }

    /// Ticks tile `key`, clears the ticks or saves their order, as `act` asks, on the open Arrange page; false when
    /// it changes nothing, as on a section a newer version saved.
    pub(super) fn settings_arrange(&self, act: Act, key: &str) -> bool {
        let known = self.shortcuts();
        let mut guard = self.window();
        let s = &mut *guard;
        let (Some(desk), Some(clock)) = (s.desk.clone(), s.clock.clone()) else {
            return false;
        };
        let owners = desk.sections();
        let Some(opened) = open(&s.spot).cloned() else {
            return false;
        };
        if pages::newer(&owners, opened.owner) {
            return false;
        }
        let pages = saved(&owners, s, &opened);
        match act {
            Act::Tile if ordered(&pages, &known).iter().any(|k| k.id.as_str() == key) => {
                s.ticks.click(key.to_owned());
                s.saved = false;
            }
            Act::Clear if s.ticks.can_save() => {
                s.ticks.clear();
                s.saved = false;
            }
            Act::Save if s.ticks.can_save() => {
                let Ok(value) = Value::try_from(s.ticks.arrange(&pages)) else {
                    return false;
                };
                if !s.queue(&*desk, opened.owner, opened.key, value, clock.now()) {
                    return false;
                }
                s.ticks.clear();
                (s.saved, s.spot.page) = (true, 0);
            }
            _ => return false,
        }
        true
    }
}
