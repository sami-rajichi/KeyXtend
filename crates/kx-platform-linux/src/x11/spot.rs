//! The pointer and the top-level window at a place, as X11 tells them; on Wayland only Xwayland's windows are known,
//! ours among them, and the pointer only while it is on one.

use super::conn::X;
use super::frame::framed;
use kx_module_api::ports::{Point, Rect};
use kx_platform::ui::UiError;
use x11rb::NONE;
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask, Window, WindowClass};

/// The pointer's place, whether a button is down, and the root's child it is on, when that one draws something.
pub(crate) struct Pointer {
    pub at: Point,
    pub pressed: bool,
    pub on: Option<Window>,
}

/// The masks of X11's five buttons.
const BUTTONS: [KeyButMask; 5] = [
    KeyButMask::BUTTON1,
    KeyButMask::BUTTON2,
    KeyButMask::BUTTON3,
    KeyButMask::BUTTON4,
    KeyButMask::BUTTON5,
];

/// The pointer now.
///
/// # Errors
/// `Refused` when the server will not say.
pub(crate) fn pointer(x: &X) -> Result<Pointer, UiError> {
    let now = x.reply(x.conn.query_pointer(x.root))?;
    Ok(Pointer {
        at: Point {
            x: now.root_x.into(),
            y: now.root_y.into(),
        },
        pressed: BUTTONS.iter().any(|&b| now.mask.contains(b)),
        on: drawn(x, now.child),
    })
}

/// The topmost window in the root that takes clicks at `at`, as the server's own search by shape finds it.
pub(crate) fn at(x: &X, at: Point) -> Option<Window> {
    child(x, x.root, at).and_then(|w| drawn(x, w))
}

/// `win` when it draws something; GNOME keeps a window over the whole screen that only takes clicks.
fn drawn(x: &X, win: Window) -> Option<Window> {
    let seen = |w: &Window| {
        let about = x.reply(x.conn.get_window_attributes(*w));
        about.is_ok_and(|a| a.class != WindowClass::INPUT_ONLY)
    };
    Some(win).filter(|&w| w != NONE).filter(seen)
}

/// The app window at `at` inside `top`, which may be a window manager's frame: the first one down that names its
/// process, else `top` itself.
pub(crate) fn client(x: &X, top: Window, at: Point) -> Window {
    let named = |w: Window| x.longs(w, x.atoms.pid).is_ok_and(|p| !p.is_empty());
    let mut win = top;
    while !named(win) {
        match child(x, win, at) {
            Some(next) => win = next,
            None => return top,
        }
    }
    win
}

/// The box a user sees for `win`, in the root's pixels: without its app's shadow or with its frame; none when it went.
pub(crate) fn frame_box(x: &X, win: Window) -> Option<Rect> {
    let sides = |prop| x.longs(win, prop).unwrap_or_default();
    let client = bounds(x, win)?;
    Some(framed(
        client,
        &sides(x.atoms.shadow),
        &sides(x.atoms.frame),
    ))
}

/// The box of `win` itself, in the root's pixels.
fn bounds(x: &X, win: Window) -> Option<Rect> {
    let size = x.reply(x.conn.get_geometry(win)).ok()?;
    let at = x
        .reply(x.conn.translate_coordinates(win, x.root, 0, 0))
        .ok()?;
    Some(Rect {
        x: at.dst_x.into(),
        y: at.dst_y.into(),
        w: size.width.into(),
        h: size.height.into(),
    })
}

/// The child of `win` at `at`, a place in the root.
fn child(x: &X, win: Window, at: Point) -> Option<Window> {
    let (px, py) = (i16::try_from(at.x).ok()?, i16::try_from(at.y).ok()?);
    let there = x.conn.translate_coordinates(x.root, win, px, py);
    let child = x.reply(there).ok()?.child;
    (child != NONE).then_some(child)
}
