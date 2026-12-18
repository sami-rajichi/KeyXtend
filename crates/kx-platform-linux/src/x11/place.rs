//! Where our unmanaged windows go as they come on screen: on top with the windows they own, as Windows puts them, while
//! one the app laid under others goes back there. X11 itself leaves a window where it was before it hid.

use super::conn::X;
use super::ops::{raise, restack, route, shown, titled};
use super::order::{Seen, each, family, raise_order};
use super::{floor, plan::Route};
use kx_platform::ui::UiError;
use std::collections::{BTreeMap, BTreeSet};
use x11rb::protocol::xproto::{ConnectionExt as _, StackMode, Window};

/// Where the app laid our windows, by their title.
pub(super) type Places = BTreeMap<String, Place>;

/// A place under others of ours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Under every other one that shows.
    Low,
    /// Just under the one with this title.
    Under(String),
}

/// Lays our windows titled `title` at `place`.
///
/// # Errors
/// `NoWindow` when none has that title or the one to go under does not show, `Refused` when the server refuses.
pub(super) fn lay(x: &X, title: &str, place: &Place) -> Result<(), UiError> {
    floor::sink(x);
    match place {
        Place::Low => low(x, title),
        Place::Under(other) => under(x, title, other),
    }
}

/// Raises `kept`, our windows bottom to top, each family in its order along `route`; one the app laid somewhere does not
/// go up but back to its place under the others.
///
/// # Errors
/// `Refused` when the server refuses a raise.
pub(super) fn lift(x: &X, kept: &[Seen], places: &Places, route: Route) -> Result<(), UiError> {
    let titled = kept.iter().map(|&s| (s, x.title(s.id)));
    let (laid, free): (Vec<_>, Vec<_>) = titled.partition(|(_, t)| places.contains_key(t));
    let free: Vec<Seen> = free.into_iter().map(|(s, _)| s).collect();
    raise(x, &raise_order(&free), route)?;
    let back: BTreeSet<String> = laid.into_iter().map(|(_, title)| title).collect();
    for (title, place) in places.iter().filter(|(t, _)| back.contains(*t)) {
        // The one it lies under may have hidden meanwhile; it comes back with the next lift.
        let _ = lay(x, title, place);
    }
    Ok(())
}

/// Our window `win` came on screen: it goes where `places` has its title, else on top with the windows it owns.
///
/// # Errors
/// As `lay`'s.
pub(super) fn risen(x: &X, places: &Places, win: Window) -> Result<(), UiError> {
    let title = x.title(win);
    if let Some(place) = places.get(&title) {
        return lay(x, &title, place);
    }
    let family = family(&shown(x, &[], None)?, win);
    lift(x, &family, places, Route::Direct)
}

/// Puts our unmanaged windows titled `title`, shown or not, just under the lowest other one of ours that shows, or on
/// top of every window while none does.
fn low(x: &X, title: &str) -> Result<(), UiError> {
    let all = x.reply(x.conn.query_tree(x.root))?.children;
    let ours = |&w: &Window| x.ours(w) && x.unmanaged(w).unwrap_or(false);
    let (low, rest): (Vec<Window>, Vec<Window>) = all
        .into_iter()
        .filter(ours)
        .partition(|&w| x.title(w) == title);
    if low.is_empty() {
        return Err(UiError::NoWindow);
    }
    let floor = rest.into_iter().find(|&w| x.viewable(w));
    let mode = floor.map_or(StackMode::ABOVE, |_| StackMode::BELOW);
    let lay = |w| restack(x, w, floor, mode, Route::Direct);
    each(&low, x.table.codes.gone, lay).map(drop)
}

/// Puts our shown windows titled `title` just under the one titled `other`.
fn under(x: &X, title: &str, other: &str) -> Result<(), UiError> {
    let above = *titled(x, other)?.last().ok_or(UiError::NoWindow)?;
    let route = route(x);
    let below = |w| restack(x, w, Some(above), StackMode::BELOW, route);
    titled(x, title)?.into_iter().try_for_each(below)
}
