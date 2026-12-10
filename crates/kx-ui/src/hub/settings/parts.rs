//! Keyboard parts (P13): the top bar's parts the `ui` hides through `[ui] bar_hide`, and the side block the row that
//! opens the page switches; a live preview, and the room for word chips each part beside the lane frees.

use super::pages::{self, Opened, tie_of};
use super::ranges::reach;
use super::rows::{Cx, SWITCH, shown_values};
use super::{Spot, State};
use crate::I18n;
use crate::hub::Hub;
use crate::i18n::keys::{SET_OFF, SET_ON, SET_PARTS_NOTE, SET_PARTS_SIDE_OFF, SIZE, SIZES};
use crate::settings::{BAR_HIDE, BarPart, freed};
use kx_module_api::ModuleId;
use kx_module_api::page::{Section, SubPage};
use kx_module_api::ports::{CHIPS_KEY, OwnerSection, SettingsDesk, lane_room};
use serde::Serialize;
use toml::{Table, Value};

/// Keyboard parts as the window draws it: its switches, then the preview.
#[derive(Serialize)]
pub(super) struct PartsView {
    rows: Vec<PartRow>,
    preview: Preview,
}

/// A switch, drawn as a switch row is: the owner and key a click sends back, its name and hint, whether the part
/// shows and its On or Off word; one slot, with its own card, always live, and read-only as its owner's section is.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Plain data for QML: the flags a switch row reads."
)]
struct PartRow {
    owner: &'static str,
    key: String,
    kind: &'static str,
    label: String,
    hint: String,
    on: bool,
    value: String,
    slots: usize,
    head: bool,
    live: bool,
    read_only: bool,
}

/// The keyboard in miniature: the parts that show, the size letters, the chips the lane offers with their sample words,
/// the note of the parts that always stay, and the room in words; no room without prediction.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Plain data for QML: each flag is one part the preview draws."
)]
struct Preview {
    sizes: bool,
    mode: bool,
    word_menu: bool,
    letters: Vec<String>,
    side: bool,
    words: Vec<String>,
    note: String,
    room: Option<String>,
}

/// What the page reads: the `ui`'s hidden parts and the side block, each as shown with the changes that wait.
struct Shown {
    hidden: Vec<BarPart>,
    side: bool,
}

/// The open Keyboard parts page, if `spot` shows it.
fn open(spot: &Spot) -> Option<&Opened> {
    spot.sub.as_ref().filter(|o| o.sub == SubPage::Parts)
}

/// The parts as shown on the page `opened` names; a bar part that does not read shows, and a side block that does not
/// read takes its owner's default.
fn shown(owners: &[OwnerSection], s: &State, opened: &Opened) -> Shown {
    let ui = owners.iter().find(|o| o.owner == crate::ID);
    let mut values = ui.map(|o| o.values.clone()).unwrap_or_default();
    values.extend(s.pending.over(crate::ID));
    let hidden = values
        .get(BAR_HIDE)
        .cloned()
        .and_then(|v| v.try_into().ok());
    let placed = pages::find(owners, opened.owner.as_str(), &opened.key);
    let first = placed.as_ref().map(|p| &p.owner.defaults);
    let first = first.and_then(|d| d.get(&opened.key).and_then(Value::as_bool));
    let own = placed.map(|p| shown_values(p, &s.pending.over(opened.owner)));
    let side = own.and_then(|v| v.get(&opened.key).and_then(Value::as_bool));
    Shown {
        hidden: hidden.unwrap_or_default(),
        side: side.or(first).unwrap_or_default(),
    }
}

/// Part `part`'s id, as `[ui] bar_hide` spells it.
fn id(part: BarPart) -> String {
    Value::try_from(part)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Switch `key` of `owner` in `t`'s words, its part shown when `on`; read-only while a newer version saved the
/// owner's section among `owners`.
fn row(t: &I18n, owners: &[OwnerSection], owner: ModuleId, key: String, on: bool) -> PartRow {
    let (label, hint) = t.set_part(&key);
    PartRow {
        owner: owner.as_str(),
        key,
        kind: SWITCH,
        label,
        hint,
        on,
        value: t.text(if on { SET_ON } else { SET_OFF }),
        slots: 1,
        head: true,
        live: true,
        read_only: pages::newer(owners, owner),
    }
}

impl PartsView {
    /// True when a switch shows read-only, so the footer says why.
    pub(super) fn read_only(&self) -> bool {
        self.rows.iter().any(|r| r.read_only)
    }
}

/// The page at `s.spot`, worded by `cx`; none on any other page. The sample words start again when the lane offers
/// more chips than they hold.
pub(super) fn view(cx: &Cx<'_>, owners: &[OwnerSection], s: &State) -> Option<PartsView> {
    let opened = open(&s.spot)?;
    let now = shown(owners, s, opened);
    let t = cx.t;
    let shows = |p: &BarPart| row(t, owners, crate::ID, id(*p), !now.hidden.contains(p));
    let mut rows: Vec<PartRow> = BarPart::ALL.iter().map(shows).collect();
    let mut side = row(t, owners, opened.owner, opened.key.clone(), now.side);
    if !now.side {
        side.hint = t.text(SET_PARTS_SIDE_OFF);
    }
    rows.push(side);
    let chips = room(cx.desk, owners, s, &now.hidden);
    let preview = Preview {
        sizes: !now.hidden.contains(&BarPart::Sizes),
        mode: !now.hidden.contains(&BarPart::Mode),
        word_menu: !now.hidden.contains(&BarPart::WordMenu),
        letters: SIZES.into_iter().map(|id| t.name_of(SIZE, id)).collect(),
        side: now.side,
        words: t
            .set_words()
            .into_iter()
            .cycle()
            .take(chips.unwrap_or_default())
            .collect(),
        note: t.text(SET_PARTS_NOTE),
        room: chips.map(|n| t.set_room(n)),
    };
    Some(PartsView { rows, preview })
}

/// The chips the lane offers with `hidden` parts: prediction's `chips` and one per part freed beside the lane, up to the
/// top of the row's reach; none when no owner has that row.
fn room(
    desk: &dyn SettingsDesk,
    owners: &[OwnerSection],
    s: &State,
    hidden: &[BarPart],
) -> Option<usize> {
    let rows = pages::rows(owners, Section::Predict, false);
    let placed = rows.into_iter().find(|p| p.row.key == CHIPS_KEY)?;
    let owner = placed.owner.owner;
    let over = s.pending.over(owner);
    let values = shown_values(placed, &over);
    let check = |changes: &Table| {
        let mut all = over.clone();
        all.extend(changes.clone());
        desk.try_values(owner, &all).is_ok()
    };
    let top = reach(placed.row, tie_of(placed.page, placed.row), &values, &check)?.high;
    let byte = |v: &Value| v.as_integer().and_then(|i| u8::try_from(i).ok());
    let chips = byte(values.get(CHIPS_KEY)?)?;
    Some(usize::from(lane_room(chips, freed(hidden), byte(&top)?)))
}

impl Hub {
    /// Flips part `key` of `owner` on the open Keyboard parts page: a top-bar part in `[ui] bar_hide`, kept in the
    /// parts' order, or the side block of the row that opened it; false when it changes nothing, as on a section a
    /// newer version saved.
    pub(super) fn settings_part(&self, owner: &str, key: &str) -> bool {
        let mut guard = self.window();
        let s = &mut *guard;
        let (Some(desk), Some(clock)) = (s.desk.clone(), s.clock.clone()) else {
            return false;
        };
        let owners = desk.sections();
        let Some(opened) = open(&s.spot).cloned() else {
            return false;
        };
        let now = shown(&owners, s, &opened);
        let (id, key, value) = if owner == opened.owner.as_str() && key == opened.key {
            (opened.owner, opened.key.clone(), Value::Boolean(!now.side))
        } else {
            let part = BarPart::ALL
                .into_iter()
                .find(|p| owner == crate::ID.as_str() && id(*p) == key);
            let Some(part) = part else {
                return false;
            };
            let hide = !now.hidden.contains(&part);
            let kept = BarPart::ALL
                .into_iter()
                .filter(|p| (*p == part && hide) || (*p != part && now.hidden.contains(p)));
            let Ok(list) = Value::try_from(kept.collect::<Vec<_>>()) else {
                return false;
            };
            (crate::ID, BAR_HIDE.to_owned(), list)
        };
        !pages::newer(&owners, id) && s.queue(&*desk, id, key, value, clock.now())
    }
}
