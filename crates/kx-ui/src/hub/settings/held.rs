//! The list an open Apps or Email endings sub-page edits (edge 11, 12): its items as shown with the changes that wait,
//! the owner's check of a new list, the footer's actions and note the sub-page draws, and its clicks. Logs name the
//! key only, never an item or typed text.

use super::acts::Act;
use super::pages;
use super::rows::{Cx, shown_values};
use super::{State, apps, endings, lists};
use crate::hub::Hub;
use kx_module_api::page::{Section, SubPage};
use kx_module_api::ports::{OwnerSection, SettingsDesk};
use kx_module_api::{ModuleId, Mono};
use serde::Serialize;
use std::ops::Range;
use toml::Value;

/// The open list sub-page: which, its opening row, whether its Add view shows, and its items and defaults.
pub(super) struct Held {
    pub sub: SubPage,
    pub owner: ModuleId,
    pub key: String,
    /// The opening row's section, which names its hint.
    pub section: Section,
    pub adding: bool,
    pub items: Vec<String>,
    pub defaults: Vec<String>,
    /// A newer version saved the owner's section, so the list shows read-only.
    pub newer: bool,
}

/// A footer action: the act it sends, its name and icon, whether it may act, and whether it is the page's main one.
#[derive(Serialize)]
pub(super) struct FootAct {
    pub act: &'static str,
    pub name: String,
    pub icon: String,
    pub on: bool,
    pub lit: bool,
}

/// What an open list sub-page adds to the view: its list, its footer's actions, and the note with its icon.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Listed {
    pub apps: Option<apps::AppsView>,
    pub endings: Option<endings::EndingsView>,
    pub acts: Vec<FootAct>,
    #[serde(skip)]
    pub note: Option<String>,
    pub note_icon: Option<String>,
}

/// The list sub-page open at `s`, if any, read over `owners`.
pub(super) fn held(owners: &[OwnerSection], s: &State) -> Option<Held> {
    let opened = s.spot.sub.as_ref()?;
    if !matches!(opened.sub, SubPage::Apps | SubPage::Endings) {
        return None;
    }
    let placed = pages::find(owners, opened.owner.as_str(), &opened.key)?;
    let read = |v: &toml::Table| v.get(&opened.key).map(lists::items).unwrap_or_default();
    let values = shown_values(placed, &s.pending.over(opened.owner));
    Some(Held {
        sub: opened.sub,
        owner: opened.owner,
        key: opened.key.clone(),
        section: placed.row.section,
        adding: opened.add,
        items: read(&values),
        defaults: read(&placed.owner.defaults),
        newer: pages::newer(owners, opened.owner),
    })
}

/// How many rows the open list sub-page pages: the apps open now on Apps' Add view, none on the typed line, else the
/// items.
pub(super) fn count(owners: &[OwnerSection], s: &State) -> usize {
    held(owners, s).map_or(0, |h| match (h.sub, h.adding) {
        (SubPage::Apps, true) => s.found.apps().len(),
        (_, true) => 0,
        _ => h.items.len(),
    })
}

/// The owner's check of `held`'s list set to a value, over the changes that wait.
pub(super) fn check<'a>(
    desk: &'a dyn SettingsDesk,
    s: &State,
    held: &'a Held,
) -> impl Fn(&Value) -> bool + 'a {
    let over = s.pending.over(held.owner);
    move |value| {
        let mut all = over.clone();
        all.insert(held.key.clone(), value.clone());
        desk.try_values(held.owner, &all).is_ok()
    }
}

/// The most items the owner's check takes, read through an item it holds or a default one; unknown with neither.
pub(super) fn limit(desk: &dyn SettingsDesk, s: &State, held: &Held) -> lists::Limit {
    let probe = held.items.first().or_else(|| held.defaults.first());
    probe.map_or(lists::Limit::Unknown, |p| {
        lists::limit(p, check(desk, s, held))
    })
}

/// Queues `items` as `held`'s list at `now`; false when the check refuses it.
pub(super) fn write(
    s: &mut State,
    desk: &dyn SettingsDesk,
    held: &Held,
    items: &[String],
    now: Mono,
) -> bool {
    s.queue(desk, held.owner, held.key.clone(), lists::value(items), now)
}

/// Removes `item` from `held`'s list, if it holds it and the check takes the shorter list.
pub(super) fn remove(
    s: &mut State,
    desk: &dyn SettingsDesk,
    held: &Held,
    item: &str,
    now: Mono,
) -> bool {
    let Some(at) = held.items.iter().position(|i| i == item) else {
        return false;
    };
    let next = lists::remove(&held.items, at, check(desk, s, held));
    next.is_some_and(|next| write(s, desk, held, &next, now))
}

/// The open list sub-page's part of the view, its rows in range `on`; empty on any other page.
pub(super) fn view(cx: &Cx<'_>, owners: &[OwnerSection], s: &State, on: Range<usize>) -> Listed {
    let Some(held) = held(owners, s) else {
        return Listed::default();
    };
    match held.sub {
        SubPage::Apps => apps::view(cx, s, &held, on),
        _ => endings::view(cx, s, &held, on),
    }
}

impl Hub {
    /// Adds, ticks, removes or takes the typed text, as `act` asks, on the open list sub-page; false when it changes
    /// nothing, as on a section a newer version saved.
    pub(super) fn settings_list(&self, act: Act, key: &str) -> bool {
        let mut guard = self.window();
        let s = &mut *guard;
        let (Some(desk), Some(clock)) = (s.desk.clone(), s.clock.clone()) else {
            return false;
        };
        let owners = desk.sections();
        let Some(held) = held(&owners, s).filter(|h| !h.newer) else {
            return false;
        };
        let now = clock.now();
        match held.sub {
            SubPage::Apps => apps::act(s, &*desk, &held, (act, key), now),
            _ => endings::act(s, &*desk, &held, (act, key), now),
        }
    }
}
