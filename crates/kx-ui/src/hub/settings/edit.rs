//! What a click does: it moves the window between sections, pages and sub-pages, changes a row's shown value at once
//! and queues its write, or asks the app to switch a feature or try it again. A click on a read-only row, past an end
//! or that the owner's check refuses changes nothing.

use super::acts::{Act, Edit, act_of};
use super::pages::{self, Opened, Placed, Room, Spot};
use super::ranges::Check;
use super::rows::shown_values;
use super::sources;
use super::view::{Items, paged};
use crate::I18n;
use crate::hub::Hub;
use kx_module_api::page::{Choices, Control, Section};
use kx_module_api::ports::{OwnerSection, SectionState};
use std::sync::Arc;
use toml::{Table, Value};

impl Hub {
    /// Does the click `kind` names (one of `acts`) on row `key` of `owner` with `arg`, on the Qt thread; true when it
    /// changed something. A bad click, which QML should never send, warns and does nothing.
    pub fn settings_act(self: &Arc<Self>, kind: &str, owner: &str, key: &str, arg: i32) -> bool {
        // The kind, owner and key QML sent are never logged; a wrong one could carry anything, typed text too.
        let Ok(act) = act_of(kind, key, arg) else {
            tracing::warn!(arg, "QML sent an unknown settings click or a bad argument");
            return false;
        };
        let (before, missed) = {
            let mut s = self.window();
            s.left_out = None;
            (s.spot.sub.clone(), s.missed.take())
        };
        if missed.is_some() {
            self.settings_woken();
        }
        let done = match act {
            Act::Edit(Edit::Press) => match self.settings_press(owner, key) {
                Some(opened) => return opened,
                None => self.settings_edit(owner, key, Edit::Press),
            },
            Act::Edit(Edit::Flip) => self
                .settings_sign_in(owner, key)
                .unwrap_or_else(|| self.settings_edit(owner, key, Edit::Flip)),
            Act::Edit(edit) => self.settings_edit(owner, key, edit),
            Act::Feature(on) => self.settings_switch(owner, on),
            Act::Retry => self.settings_retry(owner),
            Act::Tile | Act::Clear | Act::Save => self.settings_arrange(act, key),
            Act::Part => self.settings_part(owner, key),
            Act::Add | Act::App | Act::Remove | Act::Type => self.settings_list(act, key),
            Act::Lang => self.settings_lang(key),
            nav => self.settings_go(nav, owner, key),
        };
        if done {
            if matches!(act, Act::Section(Section::System)) {
                self.settings_sign_in_read();
            }
            self.settings_refetch(before.as_ref());
            self.settings_woken();
        }
        done
    }

    /// Moves the window as `act` asks; false when it cannot go there. Arrange's ticks and saved line, and the typed
    /// line's text, go with their page.
    fn settings_go(&self, act: Act, owner: &str, key: &str) -> bool {
        let (room, known, t) = (self.room(), self.shortcuts(), self.i18n());
        let mut s = self.window();
        let Some(desk) = s.desk.clone() else {
            return false;
        };
        let owners = desk.sections();
        let state = &mut *s;
        let items = Items::of(&owners, state, &known);
        let room = Room {
            grown: &state.grown,
            ..room
        };
        let before = state.spot.sub.clone();
        let moved = go(
            &mut state.spot,
            act,
            &owners,
            (items, room),
            (owner, key),
            &t,
        );
        if moved && state.spot.sub != before {
            state.ticks.clear();
            state.typed.clear();
            state.saved = false;
        }
        moved
    }

    /// Changes row `key` of `owner` as `edit` asks, checked over the changes that wait, and queues the write.
    pub(super) fn settings_edit(&self, owner: &str, key: &str, edit: Edit) -> bool {
        let mut s = self.window();
        let (Some(desk), Some(clock)) = (s.desk.clone(), s.clock.clone()) else {
            return false;
        };
        let owners = desk.sections();
        let Some(placed) = pages::find(&owners, owner, key) else {
            return false;
        };
        let id = placed.owner.owner;
        if placed.owner.state == SectionState::Newer {
            return false;
        }
        let over = s.pending.over(id);
        let check = |changes: &Table| {
            let mut all = over.clone();
            all.extend(changes.clone());
            desk.try_values(id, &all).is_ok()
        };
        let Some((key, value)) = self.changed(placed, &over, edit, &check) else {
            return false;
        };
        s.queue(&*desk, id, key, value, clock.now())
    }

    /// The change `edit` makes to `placed`'s row shown over `over`, as its key and value, if `check` takes it.
    fn changed(
        &self,
        placed: Placed<'_>,
        over: &Table,
        edit: Edit,
        check: &Check<'_>,
    ) -> Option<(String, Value)> {
        let values = shown_values(placed, over);
        let now = values.get(&placed.row.key);
        let row = sources::listed(placed.row, &self.themes, &placed.owner.offers, now);
        let key = row.key.as_str();
        let (key, value) = match (edit, &row.control) {
            (Edit::Step(up), _) => (key, row.moved(&values, up, fits(check, key))?),
            (Edit::Flip, _) => (key, row.flipped(&values, fits(check, key))?),
            (Edit::Pick(at), Control::Choice(Choices::Listed(list))) => {
                let v = list.get(at).filter(|&v| values.get(key) != Some(v));
                (key, v.filter(|&v| fits(check, key)(v))?.clone())
            }
            (Edit::Tick(at), Control::Chips { choices, .. }) => (
                key,
                row.ticked(&values, choices.get(at)?, fits(check, key))?,
            ),
            (Edit::Toggle(at), Control::Toggles(flags)) => {
                let flag = flags.get(at)?.as_str();
                (flag, row.toggled(&values, flag, fits(check, flag))?)
            }
            (Edit::Press, Control::Button(_)) => {
                let resets = row.resets.as_deref()?;
                (resets, reset(placed.owner, resets, &values, check)?)
            }
            _ => return None,
        };
        Some((key.to_owned(), value))
    }
}

/// Moves `spot` as `act` asks, opening the sub-page of row `at` (its owner and key) or turning the page of its rows or
/// items as `fill`'s room holds them, its notes in `t`'s words; false when it cannot go there.
fn go(
    spot: &mut Spot,
    act: Act,
    owners: &[OwnerSection],
    fill: (Items, Room<'_>),
    at: (&str, &str),
    t: &I18n,
) -> bool {
    match act {
        Act::Section(section) => {
            *spot = Spot {
                section,
                ..Spot::default()
            };
        }
        Act::Advanced if spot.sub.is_none() && pages::has_advanced(owners, spot.section) => {
            (spot.advanced, spot.page) = (true, 0);
        }
        Act::Back => match spot.sub.take() {
            Some(opened) if opened.add => {
                let list = Opened {
                    add: false,
                    ..opened
                };
                (spot.sub, spot.page) = (Some(list), 0);
            }
            Some(opened) => spot.page = opened.from,
            None if spot.advanced => (spot.advanced, spot.page) = (false, 0),
            None => return false,
        },
        Act::Page(back) => return turned(spot, owners, fill, back, t),
        Act::Open => return opened(spot, owners, at.0, at.1),
        _ => return false,
    }
    true
}

/// Turns `spot`'s list a page, `back` or on, its rows or `items` filling pages as `room` holds them, its notes in
/// `t`'s words; false past either end.
fn turned(
    spot: &mut Spot,
    owners: &[OwnerSection],
    (items, room): (Items, Room<'_>),
    back: bool,
    t: &I18n,
) -> bool {
    let placed = pages::at(owners, spot);
    let (all, at) = paged(spot, &placed, items, room, t);
    let count = all.len();
    let to = if back {
        at.checked_sub(1)
    } else {
        Some(at + 1)
    };
    let Some(to) = to.filter(|to| *to < count) else {
        return false;
    };
    spot.page = to;
    true
}

/// Opens the sub-page row `key` of `owner` opens over `spot`, noting the page to come back to; false for no such row.
fn opened(spot: &mut Spot, owners: &[OwnerSection], owner: &str, key: &str) -> bool {
    let Some(placed) = pages::find(owners, owner, key) else {
        return false;
    };
    let (Control::List(sub) | Control::Opens(sub)) = placed.row.control else {
        return false;
    };
    let (owner, key, from) = (placed.owner.owner, key.to_owned(), spot.page);
    (spot.sub, spot.page) = (
        Some(Opened {
            sub,
            owner,
            key,
            from,
            add: false,
        }),
        0,
    );
    true
}

/// The default of `key`, which a reset button writes, unless it shows already or `check` refuses it.
fn reset(owner: &OwnerSection, key: &str, values: &Table, check: &Check<'_>) -> Option<Value> {
    let default = owner.defaults.get(key)?;
    let changed = values.get(key) != Some(default) && fits(check, key)(default);
    changed.then(|| default.clone())
}

/// `check` of `key` set to a value alone, over the changes that wait.
fn fits<'a>(check: &'a Check<'a>, key: &'a str) -> impl Fn(&Value) -> bool + 'a {
    move |v| check(&Table::from_iter([(key.to_owned(), v.clone())]))
}
