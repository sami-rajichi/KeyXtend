//! A section page's row as QML reads it: its words, its kind and style, the slots it takes and whether it has a head,
//! whether it is live, read-only or refused, and its control's parts from `controls`. Every value shows with the
//! changes that wait laid over it.

use super::chord::Chord;
use super::controls::{self, Parts, Shown};
use super::debounce::Pending;
use super::features::FeatureRefused;
use super::pages::{Placed, Room, headed, tie_of};
use super::ranges::{crossed, typed};
use super::sources;
use crate::I18n;
use crate::i18n::keys::{SET_ABOVE, SET_BELOW, SET_REFUSED, SET_UNDER};
use kx_module_api::ModuleId;
use kx_module_api::page::{Action, Control, Row, Style};
use kx_module_api::ports::{FaceShortcut, SectionState, SettingsDesk};
use kx_theme::Themes;
use serde::Serialize;
use toml::Table;

/// Each kind's name as QML reads it, as the page file spells it.
pub(super) const SWITCH: &str = "switch";
const NUMBER: &str = "number";
const CHOICE: &str = "choice";
const CHIPS: &str = "chips";
const TOGGLES: &str = "toggles";
const LIST: &str = "list";
const BUTTON: &str = "button";
const PAGE: &str = "page";

/// What a row's view reads: the texts, the desk's check, the themes, the changes that wait, a refused write, the
/// features' refused clicks and Try agains in flight, and how rows fill a page.
pub(super) struct Cx<'a> {
    pub t: &'a I18n,
    pub desk: &'a dyn SettingsDesk,
    pub themes: &'a Themes,
    pub pending: &'a Pending,
    pub refused: Option<&'a (ModuleId, Table)>,
    pub switched: &'a [(ModuleId, FeatureRefused)],
    /// The features whose Try again waits for the app, each with the module it starts.
    pub starting: &'a [(ModuleId, ModuleId)],
    pub room: Room,
    /// The shortcuts the keyboard knows, for Arrange's tiles.
    pub known: &'a [FaceShortcut],
    /// The keyboard's layouts' languages, in its order, which Translate into lists first.
    pub layouts: &'a [String],
    /// The platform's history chord as a switch's example, if it has one.
    pub chord: Option<&'a Chord>,
}

/// One row.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RowView {
    owner: &'static str,
    key: String,
    kind: &'static str,
    style: Option<Style>,
    /// The page's slots the row takes, and whether its label and hint show on a card of their own.
    slots: usize,
    head: bool,
    label: String,
    hint: String,
    /// The note under the row, as Light or dark's.
    #[serde(skip_serializing_if = "Option::is_none")]
    aside: Option<String>,
    #[serde(flatten)]
    shown: Shown,
    live: bool,
    reason: Option<String>,
    read_only: bool,
    action: Option<Action>,
    note: Option<String>,
    /// The shortcut example before a chord switch, as Clipboard history's.
    #[serde(skip_serializing_if = "Option::is_none")]
    chord: Option<Chord>,
}

/// `placed`'s row in `cx`'s words.
#[must_use]
pub(super) fn row(cx: &Cx<'_>, placed: Placed<'_>) -> RowView {
    let (owner, offered) = (placed.owner.owner, &placed.owner.offers);
    let over = cx.pending.over(owner);
    let values = shown_values(placed, &over);
    let check = |changes: &Table| {
        let mut all = over.clone();
        all.extend(changes.clone());
        cx.desk.try_values(owner, &all).is_ok()
    };
    let row = sources::listed(placed.row, cx.themes, offered, values.get(&placed.row.key));
    let label = cx.t.set_name(row.section, &row.key);
    let source = sources::source(placed.row);
    let parts = Parts {
        t: cx.t,
        row: &row,
        source,
        offers: source.map(|s| offered.get(s)).unwrap_or_default(),
        tie: tie_of(placed.page, placed.row),
        values: &values,
        check: &check,
        label: &label,
    };
    RowView {
        owner: owner.as_str(),
        key: row.key.clone(),
        kind: kind(&row.control),
        style: row.style,
        slots: cx.room.slots(placed.row),
        head: headed(placed.row),
        hint: cx.t.set_hint(row.section, &row.key),
        aside: cx.t.set_aside(row.section, &row.key),
        shown: controls::shown(&parts),
        live: placed.page.live(placed.row, &values),
        reason: reason(cx.t, placed, &values),
        read_only: locked(placed),
        action: action(&row.control),
        note: refused(cx, placed, &values),
        chord: example(cx, &row),
        label,
    }
}

/// `placed`'s owner values with `over` laid on them, each read as its default's type.
#[must_use]
pub(super) fn shown_values(placed: Placed<'_>, over: &Table) -> Table {
    let mut values = placed.owner.values.clone();
    values.extend(over.clone());
    typed(&values, &placed.owner.defaults)
}

/// The shortcut example a chord switch shows; none for any other row.
fn example(cx: &Cx<'_>, row: &Row) -> Option<Chord> {
    cx.chord
        .filter(|_| row.style == Some(Style::Chord))
        .cloned()
}

/// The kind's name.
const fn kind(control: &Control) -> &'static str {
    match control {
        Control::Switch => SWITCH,
        Control::Number { .. } => NUMBER,
        Control::Choice(_) => CHOICE,
        Control::Chips { .. } => CHIPS,
        Control::Toggles(_) => TOGGLES,
        Control::List(_) => LIST,
        Control::Button(_) => BUTTON,
        Control::Opens(_) => PAGE,
    }
}

/// The act a button row does.
const fn action(control: &Control) -> Option<Action> {
    match control {
        Control::Button(act) => Some(*act),
        _ => None,
    }
}

/// True when a newer version saved `placed`'s section, so its row reads only (plan edge 4); Quit changes no setting, so
/// it still quits there (P15).
fn locked(placed: Placed<'_>) -> bool {
    let quits = action(&placed.row.control) == Some(Action::Quit);
    placed.owner.state == SectionState::Newer && !quits
}

/// Why `placed`'s row is not live: the switch above it to turn on, by its name; `None` when it is live or no row of its
/// page shows that switch.
fn reason(t: &I18n, placed: Placed<'_>, values: &Table) -> Option<String> {
    let key = placed.page.off_above(placed.row, values)?;
    let switch = placed.page.rows.iter().find(|r| r.key == key)?;
    Some(t.set_about(SET_UNDER, &t.set_name(switch.section, &switch.key)))
}

/// Why `placed`'s row kept its value after a refused write: the tied row's limit when the wanted value crossed the tie's,
/// else that the value was refused; `None` when no refused write holds its key or flags.
fn refused(cx: &Cx<'_>, placed: Placed<'_>, values: &Table) -> Option<String> {
    let (_, changes) = cx.refused.filter(|(o, _)| *o == placed.owner.owner)?;
    let row: &Row = placed.row;
    let flags = match &row.control {
        Control::Toggles(keys) => keys.as_slice(),
        _ => &[],
    };
    let mut keys = std::iter::once(&row.key).chain(flags);
    let wanted = keys.find_map(|k| changes.get(k))?;
    let t = cx.t;
    let crossing = tie_of(placed.page, row).and_then(|tie| {
        let below = crossed(values.get(&row.key)?, wanted, values.get(&tie.key)?)?;
        Some((below, tie))
    });
    Some(match crossing {
        Some((below, tie)) => {
            let key = if below { SET_BELOW } else { SET_ABOVE };
            t.set_about(key, &t.set_name(tie.section, &tie.key))
        }
        None => t.text(SET_REFUSED),
    })
}
