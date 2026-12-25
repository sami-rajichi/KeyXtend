//! A section page's row as QML reads it: its words, its kind and style, the slots it takes and whether it has a head,
//! whether it is live, read-only or refused, and its control's parts from `controls`. Every value shows with the
//! changes that wait laid over it.

use super::about::{self, About};
use super::chord::Chord;
use super::controls::{self, Parts, Shown};
use super::debounce::Pending;
use super::features::{FeatureRefused, idle, idle_note};
use super::pages::{Placed, Room, headed, tie_of};
use super::ranges::{crossed, typed};
use super::signin::{self, Seen};
use super::sources;
use crate::I18n;
use crate::i18n::keys::{SET_ABOVE, SET_BELOW, SET_LOOKING, SET_REFUSED, SET_UNDER};
use kx_module_api::ModuleId;
use kx_module_api::page::{Action, Control, Row, Style};
use kx_module_api::ports::{FaceShortcut, SectionState, SettingsDesk};
use kx_theme::Themes;
use serde::Serialize;
use std::ops::Not;
use std::path::Path;
use std::sync::Arc;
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
const TEXT: &str = "text";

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
    pub room: Room<'a>,
    /// The shortcuts the keyboard knows, for Arrange's tiles.
    pub known: &'a [FaceShortcut],
    /// The keyboard's layouts' languages, in its order, which Translate into lists first.
    pub layouts: &'a [String],
    /// The platform's history chord as a switch's example, if it has one.
    pub chord: Option<&'a Chord>,
    /// What the system last said of the start at sign-in.
    pub sign_in: Seen,
    /// A look for a new version that the user asked for runs.
    pub looking: bool,
    /// What the About page tells, once the app handed it over, the settings folder, and the act whose page or folder
    /// last did not open.
    pub about: Option<&'a Arc<About>>,
    pub folder: Option<&'a Path>,
    pub missed: Option<Action>,
}

/// One row.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one of the QML row's own properties"
)]
pub(super) struct RowView {
    owner: &'static str,
    key: String,
    kind: &'static str,
    style: Option<Style>,
    /// The page's slots the row takes, and whether its label and hint show on a card of their own.
    slots: usize,
    head: bool,
    /// Its control goes under its words, which need the whole width.
    #[serde(skip_serializing_if = "Not::not")]
    under: bool,
    /// The icon at its start, as About's rows have.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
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
    /// What readers hear of the line where it shows less, as a page that did not open.
    #[serde(skip_serializing_if = "Option::is_none")]
    heard: Option<String>,
    /// The shortcut example before a chord switch, as Clipboard history's.
    #[serde(skip_serializing_if = "Option::is_none")]
    chord: Option<Chord>,
}

impl RowView {
    /// The act its button does.
    pub const fn action(&self) -> Option<Action> {
        self.action
    }

    /// It is a switch, which changes a setting.
    pub fn switches(&self) -> bool {
        self.kind == SWITCH
    }

    /// What its note says, else why it is not live.
    pub fn told(&self) -> Option<&str> {
        self.note.as_deref().or(self.reason.as_deref())
    }
}

/// `placed`'s row in `cx`'s words.
#[must_use]
pub(super) fn row(cx: &Cx<'_>, placed: Placed<'_>) -> RowView {
    let (owner, offered) = (placed.owner.owner, &placed.owner.offers);
    let over = cx.pending.over(owner);
    let (values, note) = said(cx, placed, &over);
    let check = |changes: &Table| takes(cx, owner, &over, changes);
    let row = sources::listed(placed.row, cx.themes, offered, values.get(&placed.row.key));
    let (label, hint) = named(cx, &row);
    let (source, idle) = (sources::source(placed.row), idle(cx.desk, placed));
    let parts = Parts {
        t: cx.t,
        row: &row,
        source,
        offers: source.map_or_default(|s| offered.get(s)),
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
        slots: cx.room.slots(&placed),
        under: cx.room.under(&placed),
        head: headed(placed.row),
        icon: about::icon(cx, &row),
        hint,
        aside: cx.t.set_aside(row.section, &row.key),
        shown: controls::shown(&parts),
        live: idle.is_none() && placed.page.live(placed.row, &values),
        reason: (idle.map(|f| idle_note(&f, cx.t))).or_else(|| reason(cx.t, placed, &values)),
        read_only: locked(cx, placed),
        action: action(&row.control),
        note,
        heard: about::heard(cx, &row),
        chord: example(cx, &row),
        label,
    }
}

/// True when `owner`'s own check takes `changes` laid on `over`.
fn takes(cx: &Cx<'_>, owner: ModuleId, over: &Table, changes: &Table) -> bool {
    let mut all = over.clone();
    all.extend(changes.clone());
    cx.desk.try_values(owner, &all).is_ok()
}

/// `row`'s name and hint, which on the About page may tell the maker or an address.
fn named(cx: &Cx<'_>, row: &Row) -> (String, String) {
    let (section, key) = (row.section, &row.key);
    about::said(cx, row)
        .unwrap_or_else(|| (cx.t.set_name(section, key), cx.t.set_hint(section, key)))
}

/// The values `placed`'s row shows, with `over` laid on them, and its note: a refused write's, that a look runs, or that
/// a page or a folder did not open. The start at sign-in also shows what the system says.
fn said(cx: &Cx<'_>, placed: Placed<'_>, over: &Table) -> (Table, Option<String>) {
    let mut values = shown_values(placed, over);
    let mut note = refused(cx, placed, &values);
    if signin::is(placed.row) {
        cx.sign_in.lay(&mut values);
        note = note.or_else(|| cx.sign_in.note(cx.t));
    }
    let note = note.or_else(|| looking(cx, placed.row));
    (values, note.or_else(|| about::missed(cx, placed.row)))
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
        Control::Switch | Control::Worded { .. } => SWITCH,
        Control::Number { .. } => NUMBER,
        Control::Choice(_) => CHOICE,
        Control::Chips { .. } => CHIPS,
        Control::Toggles(_) => TOGGLES,
        Control::List(_) => LIST,
        Control::Button(_) => BUTTON,
        Control::Opens(_) => PAGE,
        Control::Text => TEXT,
    }
}

/// The act a button row does.
pub(super) const fn action(control: &Control) -> Option<Action> {
    match control {
        Control::Button(act) => Some(*act),
        _ => None,
    }
}

/// True when a newer version saved `placed`'s section, so its row reads only (plan edge 4); Quit, About, its sentence and
/// its keys change no setting, so they still act there (P15, P14).
pub(super) fn locked(cx: &Cx<'_>, placed: Placed<'_>) -> bool {
    let free = match &placed.row.control {
        Control::Button(a) => matches!(a, Action::Quit | Action::Licences) || about::web(cx, *a),
        Control::Opens(sub) => sub.holds_rows(),
        Control::Text => true,
        _ => false,
    };
    placed.owner.state == SectionState::Newer && !free
}

/// Why `placed`'s row is not live: the switch above it to turn on, by its name; `None` when it is live or no row of its
/// page shows that switch.
fn reason(t: &I18n, placed: Placed<'_>, values: &Table) -> Option<String> {
    let key = placed.page.off_above(placed.row, values)?;
    let switch = placed.page.rows.iter().find(|r| r.key == key)?;
    Some(t.set_about(SET_UNDER, &t.set_name(switch.section, &switch.key)))
}

/// That a look asked for runs, on Look now's row alone.
fn looking(cx: &Cx<'_>, row: &Row) -> Option<String> {
    let looks = cx.looking && action(&row.control) == Some(Action::LookNow);
    looks.then(|| cx.t.text(SET_LOOKING))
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
