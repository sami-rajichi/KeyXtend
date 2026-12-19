//! The guard's work on our windows: which ones show, each window's plan carried out, restacks and input shapes.

use super::area::short;
use super::conn::X;
use super::floor;
use super::order::{Seen, all, beyond, each};
use super::plan::{self, Holds, Marks, Route, Step};
use kx_module_api::ports::Rect;
use kx_platform::ui::UiError;
use x11rb::NONE;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{
    AtomEnum, ClipOrdering, ConfigureWindowAux, ConnectionExt as _, Rectangle, StackMode, Window,
};

/// How the guard reaches the windows' state on `x`'s display.
pub(super) fn route(x: &X) -> Route {
    if x.managed() {
        Route::Manager
    } else {
        Route::Direct
    }
}

/// The plan's numbers on `x`'s display.
pub(super) fn marks(x: &X) -> Marks {
    let (a, t) = (&x.atoms, x.table);
    Marks {
        states: a.keep.clone(),
        take_focus: a.take_focus,
        hints_len: t.icccm.hints_len,
        input_flag: t.icccm.input_flag,
        add: t.ewmh.add,
        source: t.ewmh.source,
    }
}

/// Our shown windows, managed or not, bottom to top, each with the one among them it is transient for, and whether its
/// title is one of `spare` or is `top`.
///
/// # Errors
/// `Refused` when the server will not list the windows.
pub(super) fn shown(x: &X, spare: &[&str], top: Option<&str>) -> Result<Vec<Seen>, UiError> {
    let ids: Vec<Window> = all(x.stack()?, &x.free()?)
        .into_iter()
        .filter(|&w| x.ours(w) && x.viewable(w))
        .collect();
    let seen = |&id: &Window| {
        let title = x.title(id);
        Seen {
            id,
            owner: x.owner(id).filter(|o| ids.contains(o)),
            spare: spare.contains(&title.as_str()),
            top: top == Some(title.as_str()),
        }
    };
    Ok(ids.iter().map(seen).collect())
}

/// Our shown windows titled `title`, bottom to top.
///
/// # Errors
/// `NoWindow` while none shows, `Refused` when the server will not list the windows.
pub(super) fn titled(x: &X, title: &str) -> Result<Vec<Window>, UiError> {
    let named: Vec<Window> = shown(x, &[], Some(title))?
        .into_iter()
        .filter(|s| s.top)
        .map(|s| s.id)
        .collect();
    if named.is_empty() {
        Err(UiError::NoWindow)
    } else {
        Ok(named)
    }
}

/// Makes `win` a guarded window along `route`, writing or asking only what it lacks; one no window manager manages
/// needs nothing, as none gives it the focus or moves it (ADR-0080).
///
/// # Errors
/// `Refused` when the server refuses a read or a write, as for a window gone meanwhile.
pub(super) fn apply(x: &X, win: Window, route: Route, m: &Marks) -> Result<(), UiError> {
    if reach(x, win, route)? != route {
        return Ok(());
    }
    let holds = Holds {
        hints: x.longs(win, AtomEnum::WM_HINTS)?,
        protocols: x.longs(win, x.atoms.protocols)?,
        states: x.longs(win, x.atoms.state)?,
    };
    for step in plan::plan(&holds, route, m) {
        match step {
            Step::Hints(h) => x.put(win, AtomEnum::WM_HINTS, AtomEnum::WM_HINTS, &h)?,
            Step::Protocols(p) => x.put(win, x.atoms.protocols, AtomEnum::ATOM, &p)?,
            Step::States(s) => x.put(win, x.atoms.state, AtomEnum::ATOM, &s)?,
            Step::Ask(data) => x.ask(win, x.atoms.state, data)?,
        }
    }
    Ok(())
}

/// How the guard reaches `win`: straight, when no window manager manages it, else along `route`.
///
/// # Errors
/// `Refused` when the window is gone or the server will not say.
fn reach(x: &X, win: Window, route: Route) -> Result<Route, UiError> {
    let free = route == Route::Manager && x.unmanaged(win)?;
    Ok(if free { Route::Direct } else { route })
}

/// Raises each window of `order` to the top of its layer in turn, so the last ends in front; one destroyed meanwhile is
/// skipped.
///
/// # Errors
/// `Refused` when the server refuses one otherwise; the ones before it went up.
pub(super) fn raise(x: &X, order: &[Window], route: Route) -> Result<(), UiError> {
    floor::sink(x);
    let up = |w| restack(x, w, None, StackMode::ABOVE, route);
    each(order, x.table.codes.gone, up).map(drop)
}

/// Puts `win` at the `mode` end of its layer, or just above or below `sibling`. With a window manager it asks by
/// `_NET_RESTACK_WINDOW` as a pager, the only source Mutter takes; Mutter (`handle_net_restack_window`) and `KWin`
/// (`X11Window::restackWindow`) both place it next to the sibling for Above and Below, else raise or lower it.
///
/// # Errors
/// `Refused` when the server refuses.
pub(super) fn restack(
    x: &X,
    win: Window,
    sibling: Option<Window>,
    mode: StackMode,
    route: Route,
) -> Result<(), UiError> {
    match reach(x, win, route)? {
        Route::Manager => {
            let data = plan::restack(
                x.table.ewmh.source,
                sibling.unwrap_or(NONE),
                u32::from(mode),
            );
            x.ask(win, x.atoms.restack, data)
        }
        Route::Direct => {
            let aux = ConfigureWindowAux::new().stack_mode(mode).sibling(sibling);
            x.done(x.conn.configure_window(win, &aux))
        }
    }
}

/// True when `win` lies in a layer above ours, as a notification or the active full-screen window does.
pub(super) fn higher(x: &X, win: Window) -> bool {
    let kinds = x.longs(win, x.atoms.kind).unwrap_or_default();
    let states = x.longs(win, x.atoms.state).unwrap_or_default();
    let a = &x.atoms;
    beyond(&kinds, &states, &a.higher_kinds, &a.higher_states)
}

/// Lets clicks reach `win` only inside `rects`, relative to its top-left corner: its input shape (X Shape).
///
/// # Errors
/// `Refused` when the server refuses, as without the Shape extension.
pub(super) fn shape(x: &X, win: Window, rects: &[Rect]) -> Result<(), UiError> {
    let boxes: Vec<Rectangle> = rects
        .iter()
        .map(|&r| {
            let (x, y, width, height) = short(r);
            Rectangle {
                x,
                y,
                width,
                height,
            }
        })
        .collect();
    let ordering = ClipOrdering::UNSORTED;
    x.done(
        x.conn
            .shape_rectangles(SO::SET, SK::INPUT, ordering, win, 0, 0, &boxes),
    )
}
