//! Apps that need real key presses (edge 11): the listed apps by id, each with its window's icon while open, and
//! Remove; Add shows the apps open now, where a click ticks one and Add (n) adds the ticked in tick order, skipping
//! those listed in any letter case. An app closed since it was ticked is still added by its id, one the owner's check
//! refuses is left out and named, and titles show but are never logged.

use super::acts::{self, Act};
use super::held::{self, FootAct, Held, Listed};
use super::rows::Cx;
use super::{State, lists};
use crate::i18n::keys::{
    SET_ADD, SET_ADD_N, SET_APPS_ADDED, SET_APPS_CLOSED, SET_APPS_LINE, SET_APPS_NONE,
    SET_APPS_PICK, SET_FULL, SET_REFUSED,
};
use kx_module_api::Mono;
use kx_module_api::ports::SettingsDesk;
use kx_platform::ui::OpenApp;
use lists::Refusal;
use serde::Serialize;
use std::ops::Range;

/// The apps list, or its Add view, as the window draws it.
#[derive(Serialize)]
pub(super) struct AppsView {
    adding: bool,
    line: String,
    /// The open apps' answer is still out.
    loading: bool,
    /// What shows in the rows' place when there are none.
    empty: Option<String>,
    rows: Vec<AppRow>,
}

/// A row: the app's id, its name (the id on the list, the window's title on the Add view) and the line under it, its
/// icon's URL while open, its name for readers, and whether it is listed already or ticked.
#[derive(Serialize)]
struct AppRow {
    id: String,
    name: String,
    sub: Option<String>,
    icon: Option<String>,
    label: String,
    listed: bool,
    ticked: bool,
}

/// What the last Add (n) left out; the apps list says so until the next click.
#[derive(Clone, Debug)]
pub(super) enum LeftOut {
    /// The list reached its limit, after the owner's check refused these picks, if any.
    Full(Option<Refused>),
    /// The owner's check refused every pick, so nothing changed.
    Unchanged,
    /// The owner's check refused these picks while the others went in.
    Picks(Refused),
}

/// The picks the owner's check refused: `count` of them, `first` the first.
#[derive(Clone, Debug)]
pub(super) struct Refused {
    first: String,
    count: usize,
}

impl Refused {
    /// The picks in `ids`, if any.
    fn of(ids: &[&String]) -> Option<Self> {
        let first = (*ids.first()?).clone();
        Some(Self {
            first,
            count: ids.len(),
        })
    }
}

/// True when `items` hold `id`, in any letter case.
fn listed(items: &[String], id: &str) -> bool {
    items.iter().any(|i| i.eq_ignore_ascii_case(id))
}

/// The apps list or its Add view at `s`, its rows in range `on`. The Add view keeps no note, as the mock-up; the list
/// says why the last Add (n) left a pick out, if it did.
pub(super) fn view(cx: &Cx<'_>, s: &State, held: &Held, on: Range<usize>) -> Listed {
    let ((apps, add), note) = if held.adding {
        (adding(cx, s, held, on), Some(String::new()))
    } else {
        let why = s.left_out.as_ref().map(|l| left_out(cx, s, held, l));
        (listing(cx, s, held, on), why)
    };
    let bad = &cx.themes.icons.settings.lists.bad;
    Listed {
        apps: Some(apps),
        acts: vec![add],
        note_icon: note.as_ref().filter(|n| !n.is_empty()).map(|_| bad.clone()),
        note,
        ..Listed::default()
    }
}

/// What the last Add (n) left out: the list's limit after any picks refused before it, that nothing changed, or the
/// picks refused by count and first.
fn left_out(cx: &Cx<'_>, s: &State, held: &Held, left: &LeftOut) -> String {
    match left {
        LeftOut::Full(refused) => {
            let most = held::limit(cx.desk, s, held).or(held.items.len());
            let full = cx.t.counted(SET_FULL, most);
            match refused {
                Some(r) => cx.t.set_left_full(r.count, &r.first, full),
                None => full,
            }
        }
        LeftOut::Unchanged => cx.t.text(SET_REFUSED),
        LeftOut::Picks(r) => cx.t.set_left_out(r.count, &r.first),
    }
}

/// The list: each app by its id with Remove, and Add.
fn listing(cx: &Cx<'_>, s: &State, held: &Held, on: Range<usize>) -> (AppsView, FootAct) {
    let t = cx.t;
    let row = |id: &String| AppRow {
        id: id.clone(),
        name: id.clone(),
        sub: None,
        icon: s.found.src(id),
        label: t.set_remove_item(id),
        listed: true,
        ticked: false,
    };
    let shown = held.items.get(on).unwrap_or_default();
    let apps = AppsView {
        adding: false,
        line: t.text(SET_APPS_LINE),
        loading: s.found.loading(),
        empty: held.items.is_empty().then(|| t.text(SET_APPS_NONE)),
        rows: shown.iter().map(row).collect(),
    };
    (apps, add(cx, t.text(SET_ADD), !held.newer))
}

/// The Add view: each app open now by its window's title over its id, or "Already added", and Add (n).
fn adding(cx: &Cx<'_>, s: &State, held: &Held, on: Range<usize>) -> (AppsView, FootAct) {
    let (t, found) = (cx.t, &s.found);
    let row = |a: &OpenApp| {
        let had = listed(&held.items, &a.id);
        let name = a.title.expose().clone();
        AppRow {
            sub: Some(if had {
                t.text(SET_APPS_ADDED)
            } else {
                a.id.clone()
            }),
            icon: found.src(&a.id),
            label: name.clone(),
            listed: had,
            ticked: s.ticks.number(&a.id).is_some(),
            id: a.id.clone(),
            name,
        }
    };
    let none = !found.loading() && found.apps().is_empty();
    let apps = AppsView {
        adding: true,
        line: t.text(SET_APPS_PICK),
        loading: found.loading(),
        empty: none.then(|| t.text(SET_APPS_CLOSED)),
        rows: found
            .apps()
            .get(on)
            .unwrap_or_default()
            .iter()
            .map(row)
            .collect(),
    };
    let n = s.ticks.count();
    (apps, add(cx, t.counted(SET_ADD_N, n), n > 0 && !held.newer))
}

/// The footer's Add, named `name`, acting when `on`.
fn add(cx: &Cx<'_>, name: String, on: bool) -> FootAct {
    FootAct {
        act: acts::ADD,
        name,
        icon: cx.themes.icons.settings.lists.add.clone(),
        on,
        lit: true,
    }
}

/// Does `act` on key `key` on the apps list or its Add view at `now`; false when it changes nothing.
pub(super) fn act(
    s: &mut State,
    desk: &dyn SettingsDesk,
    held: &Held,
    (act, key): (Act, &str),
    now: Mono,
) -> bool {
    match (act, held.adding) {
        (Act::Add, false) => open(s),
        (Act::Remove, false) => held::remove(s, desk, held, key, now),
        (Act::App, true) => {
            let open = s.found.apps().iter().any(|a| a.id == key);
            open && !listed(&held.items, key) && {
                s.ticks.click(key.to_owned());
                true
            }
        }
        (Act::Add, true) if s.ticks.can_save() => add_ticked(s, desk, held, now),
        _ => false,
    }
}

/// Adds the ticked apps and goes back to the list, which says what was left out.
fn add_ticked(s: &mut State, desk: &dyn SettingsDesk, held: &Held, now: Mono) -> bool {
    let (items, left) = added(s, desk, held);
    let written = items == held.items || held::write(s, desk, held, &items, now);
    s.left_out = left;
    written && back(s)
}

/// `held`'s list with the ticked apps added in tick order, skipping those listed, and what was left out: the limit
/// once the list is full, as no pick after it is tried, with the picks refused before it; else those picks alone.
fn added(s: &State, desk: &dyn SettingsDesk, held: &Held) -> (Vec<String>, Option<LeftOut>) {
    let (mut items, mut refused) = (held.items.clone(), Vec::new());
    for id in s.ticks.ticked() {
        match lists::add(&items, id, held::check(desk, s, held)) {
            Ok(next) => items = next,
            Err(Refusal::Listed) => {}
            Err(Refusal::Invalid) => refused.push(id),
            Err(Refusal::Full) => return (items, Some(LeftOut::Full(Refused::of(&refused)))),
        }
    }
    let unchanged = items == held.items;
    let left = Refused::of(&refused).map(|r| {
        if unchanged {
            LeftOut::Unchanged
        } else {
            LeftOut::Picks(r)
        }
    });
    (items, left)
}

/// Shows the Add view over the list, from its first page.
fn open(s: &mut State) -> bool {
    let Some(opened) = s.spot.sub.as_mut() else {
        return false;
    };
    (opened.add, s.spot.page) = (true, 0);
    s.ticks.clear();
    true
}

/// Goes back from the Add view to the list's first page.
fn back(s: &mut State) -> bool {
    let Some(opened) = s.spot.sub.as_mut() else {
        return false;
    };
    (opened.add, s.spot.page) = (false, 0);
    s.ticks.clear();
    true
}
