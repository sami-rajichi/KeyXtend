//! Email endings (edge 12): each ending with Remove under the row's own hint, the count note against the limit the
//! owner's check holds, and Add, dim at that limit. Add opens the typed line, checked as typed and never logged: an
//! ending like name.com may be added, while one listed in any letter case, one not like name.com and one past the limit
//! each say why.

use super::acts::{self, Act};
use super::held::{self, FootAct, Held, Listed};
use super::rows::Cx;
use super::{State, lists};
use crate::I18n;
use crate::i18n::keys::{
    SET_ADD, SET_CANCEL, SET_ENDING_AT, SET_ENDING_NEW, SET_ENDING_OK, SET_ENDING_TYPE, SET_FULL,
    SET_INVALID_ENDING, SET_LISTED,
};
use kx_module_api::Mono;
use kx_module_api::ports::SettingsDesk;
use lists::{Limit, Refusal};
use serde::Serialize;
use std::ops::Range;

/// The endings, or the typed line, as the window draws them.
#[derive(Serialize)]
pub(super) struct EndingsView {
    /// The row's own hint, over the endings.
    line: String,
    rows: Vec<EndingRow>,
    typed: Option<Typed>,
}

/// An ending, and its Remove's name for readers.
#[derive(Serialize)]
struct EndingRow {
    name: String,
    label: String,
}

/// The typed line: its name, the mark before the field, the text the field shows, the hint under it, and its check,
/// which shows once something is typed.
#[derive(Serialize)]
struct Typed {
    name: String,
    at: String,
    text: String,
    hint: String,
    ok: bool,
    check: Option<String>,
}

/// The endings or the typed line at `s`, the endings in range `on`; the count shows when the owner's check has a limit.
pub(super) fn view(cx: &Cx<'_>, s: &State, held: &Held, on: Range<usize>) -> Listed {
    if held.adding {
        return typed_line(cx, s, held);
    }
    let (t, icons) = (cx.t, &cx.themes.icons.settings.lists);
    let (limit, n) = (held::limit(cx.desk, s, held), held.items.len());
    let room = limit.room(n) && !held.newer;
    let row = |e: &String| EndingRow {
        name: e.clone(),
        label: t.set_remove_item(e),
    };
    let shown = held.items.get(on).unwrap_or_default();
    let endings = EndingsView {
        line: t.set_hint(held.section, &held.key),
        rows: shown.iter().map(row).collect(),
        typed: None,
    };
    let note = match limit {
        Limit::Most(most) => Some(t.set_endings(n, most)),
        Limit::Unlimited | Limit::Unknown => None,
    };
    Listed {
        endings: Some(endings),
        acts: vec![foot(acts::ADD, t.text(SET_ADD), &icons.add, room)],
        note_icon: note.as_ref().map(|_| icons.ending.clone()),
        note,
        ..Listed::default()
    }
}

/// The typed line with its check, and Cancel and Add, Add dim until the check passes; the footer keeps no note.
fn typed_line(cx: &Cx<'_>, s: &State, held: &Held) -> Listed {
    let (t, icons) = (cx.t, &cx.themes.icons.settings.lists);
    let most = held::limit(cx.desk, s, held).or(held.items.len());
    let (ok, check) = checked(t, &s.typed, most, &added(cx.desk, s, held));
    let typed = Typed {
        name: t.text(SET_ENDING_NEW),
        at: t.text(SET_ENDING_AT),
        text: s.typed.clone(),
        hint: t.text(SET_ENDING_TYPE),
        ok,
        check,
    };
    let endings = EndingsView {
        line: t.set_hint(held.section, &held.key),
        rows: Vec::new(),
        typed: Some(typed),
    };
    let mut cancel = foot(acts::BACK, t.text(SET_CANCEL), &icons.cancel, true);
    cancel.lit = false;
    Listed {
        endings: Some(endings),
        acts: vec![cancel, foot(acts::ADD, t.text(SET_ADD), &icons.add, ok)],
        note: Some(String::new()),
        ..Listed::default()
    }
}

/// A lit footer action sending `act`, named `name` with `icon`, acting when `on`.
fn foot(act: &'static str, name: String, icon: &str, on: bool) -> FootAct {
    FootAct {
        act,
        name,
        icon: icon.to_owned(),
        on,
        lit: true,
    }
}

/// `held`'s list with the typed text added, or why it is refused.
fn added(desk: &dyn SettingsDesk, s: &State, held: &Held) -> Result<Vec<String>, Refusal> {
    lists::add(&held.items, &s.typed, held::check(desk, s, held))
}

/// Whether `typed` may be added, and the check's words once something is typed, from `added`; a full list names its
/// limit, `most`.
fn checked(
    t: &I18n,
    typed: &str,
    most: usize,
    added: &Result<Vec<String>, Refusal>,
) -> (bool, Option<String>) {
    if typed.is_empty() {
        return (false, None);
    }
    let words = match added {
        Ok(_) => return (true, Some(t.text(SET_ENDING_OK))),
        Err(Refusal::Listed) => t.text(SET_LISTED),
        Err(Refusal::Invalid) => t.text(SET_INVALID_ENDING),
        Err(Refusal::Full) => t.counted(SET_FULL, most),
    };
    (false, Some(words))
}

/// Does `act` with key `key` on the endings or the typed line at `now`; false when it changes nothing.
pub(super) fn act(
    s: &mut State,
    desk: &dyn SettingsDesk,
    held: &Held,
    (act, key): (Act, &str),
    now: Mono,
) -> bool {
    match (act, held.adding) {
        (Act::Add, false) => held::limit(desk, s, held).room(held.items.len()) && turn(s, true),
        (Act::Remove, false) => held::remove(s, desk, held, key, now),
        (Act::Type, true) => {
            key.clone_into(&mut s.typed);
            true
        }
        (Act::Add, true) => {
            let next = added(desk, s, held);
            next.is_ok_and(|next| held::write(s, desk, held, &next, now)) && turn(s, false)
        }
        _ => false,
    }
}

/// Opens the typed line empty, or goes back from it to the endings' first page.
fn turn(s: &mut State, add: bool) -> bool {
    let Some(opened) = s.spot.sub.as_mut() else {
        return false;
    };
    (opened.add, s.spot.page) = (add, 0);
    s.typed.clear();
    true
}
