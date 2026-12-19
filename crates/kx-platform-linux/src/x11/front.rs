//! The last window in front that is not ours, by its id, type and state alone, and giving it the focus back (ADR-0064).
//! On Wayland, X11 sees no native window's focus, so the guard gives none back there (ADR-0074).

use super::conn::X;
use super::ops::route;
use super::order::reachable;
use super::plan::{self, Route};
use x11rb::CURRENT_TIME;
use x11rb::protocol::xproto::{ConnectionExt as _, InputFocus, Window};

/// The window that has the focus, as the window manager says; `None` without one, as while a Wayland app has it.
pub(super) fn active(x: &X) -> Option<Window> {
    let active = x.longs(x.root, x.atoms.active).ok()?;
    active.first().copied().filter(|&w| w != 0)
}

/// True when the focus may go back to `win`: another app's shown window, not a panel, the desktop or minimised.
pub(super) fn typable(x: &X, win: Window) -> bool {
    if x.ours(win) || !x.viewable(win) {
        return false;
    }
    let kinds = x.longs(win, x.atoms.kind).unwrap_or_default();
    let states = x.longs(win, x.atoms.state).unwrap_or_default();
    reachable(&kinds, &states, &x.atoms.untypable, x.atoms.hidden)
}

/// The last front window: the one in front, else `noted`, else, with `fallback`, the topmost other window the focus
/// may go to.
pub(super) fn last(x: &X, noted: Option<Window>, fallback: bool) -> Option<Window> {
    let reach = |w: &Window| typable(x, *w);
    let front = active(x).filter(reach);
    let next = || x.stack().ok()?.into_iter().rev().find(reach);
    let found = front.or_else(|| noted.filter(reach));
    found.or_else(|| fallback.then(next).flatten())
}

/// Gives the focus to the last front window, found afresh, while one of ours has it, unless that one is titled `keep`;
/// with none in reach nothing gets it, so the window manager picks.
pub(super) fn give_back(x: &X, noted: Option<Window>, keep: Option<&str>) {
    let Some(front) = active(x).filter(|&w| x.ours(w)) else {
        return;
    };
    if keep.is_some_and(|k| x.title(front) == k) {
        return;
    }
    let Some(to) = last(x, noted, true) else {
        return;
    };
    // A refused hand-over leaves the focus where it is, which the next guard run tries again.
    let _ = match route(x) {
        Route::Manager => x.ask(
            to,
            x.atoms.active,
            plan::activate(x.table.ewmh.source, CURRENT_TIME, front),
        ),
        Route::Direct => x.done(x.conn.set_input_focus(InputFocus::PARENT, to, CURRENT_TIME)),
    };
}
