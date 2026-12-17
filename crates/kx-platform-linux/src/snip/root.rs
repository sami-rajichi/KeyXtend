//! The screens' pixels straight from the X server, as X11 gives them, and the windows a pick may take, front first.

use super::frame::framed;
use crate::x11::{X, bounds, short};
use kx_module_api::ports::{FreezeError, FrozenScreen, Rect, Shot};
use kx_platform::snip::{Looks, Seen};
use kx_platform::ui::UiError;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat, ImageOrder, Window};

/// Bits in a pixel as `Shot` holds it, and the bytes' places in it: blue, green, then red.
const PIXEL_BITS: u8 = 32;
const MASKS: [u32; 3] = [0xFF, 0xFF00, 0x00FF_0000];
/// Every plane of a pixel.
const ALL_PLANES: u32 = u32::MAX;

/// Each of `screens` as the server shows it now, asked for in one go so all show one moment.
///
/// # Errors
/// `Refused` with `pixels` when the screen's pixels lie in another order, else with the server's code.
pub(super) fn grab(
    x: &X,
    screens: &[(Rect, u32)],
    pixels: i32,
) -> Result<Vec<FrozenScreen>, FreezeError> {
    let odd = FreezeError::Refused(pixels);
    if !plain(x) {
        return Err(odd);
    }
    let ask = |&(rect, _): &(Rect, u32)| {
        let (left, top, wide, tall) = short(rect);
        let whole = ImageFormat::Z_PIXMAP;
        x.conn
            .get_image(whole, x.root, left, top, wide, tall, ALL_PLANES)
    };
    let asked: Vec<_> = screens.iter().map(ask).collect();
    let made = asked
        .into_iter()
        .zip(screens)
        .map(|(answer, &(rect, dpi))| {
            let data = x.reply(answer).map_err(code)?.data;
            let side = |n: i32| u32::try_from(n).ok();
            let shot = side(rect.w)
                .zip(side(rect.h))
                .and_then(|(w, h)| Shot::new(w, h, data));
            shot.and_then(|s| FrozenScreen::new(rect, dpi, s))
                .ok_or(odd)
        });
    made.collect()
}

/// The refusal a failed ask of the server reads as.
pub(super) fn code(e: UiError) -> FreezeError {
    match e {
        UiError::Refused(code) => FreezeError::Refused(code),
        UiError::NoWindow => {
            tracing::warn!(error = %e, "the X server gave no screen");
            FreezeError::Refused(0)
        }
    }
}

/// True when the root window's pixels lie as `Shot` holds them, as on every PC for years.
fn plain(x: &X) -> bool {
    let setup = x.conn.setup();
    let Some(screen) = setup.roots.iter().find(|s| s.root == x.root) else {
        return false;
    };
    let sized = setup.pixmap_formats.iter().any(|f| {
        let held = (f.bits_per_pixel, f.scanline_pad);
        f.depth == screen.root_depth && held == (PIXEL_BITS, PIXEL_BITS)
    });
    let visuals = screen.allowed_depths.iter().flat_map(|d| &d.visuals);
    let ordered = visuals
        .filter(|v| v.visual_id == screen.root_visual)
        .any(|v| [v.blue_mask, v.green_mask, v.red_mask] == MASKS);
    setup.image_byte_order == ImageOrder::LSB_FIRST && sized && ordered
}

/// Every window the window manager lists, front first, with how it shows; only a shown one's frame is read.
pub(super) fn windows(x: &X) -> Vec<(Rect, Seen)> {
    let first = |prop| x.longs(x.root, prop).ok()?.first().copied();
    let now = first(x.atoms.desktop);
    let stack = x.stack().unwrap_or_default();
    let told = stack.into_iter().rev().map(|win| {
        let seen = Seen::of(&Look { x, win, now });
        let sides = |prop| x.longs(win, prop).unwrap_or_default();
        let frame = || {
            Some(framed(
                bounds(x, win)?,
                &sides(x.atoms.shadow),
                &sides(x.atoms.frame),
            ))
        };
        let none = Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        let shown = seen == Seen::Shown;
        (shown.then(frame).flatten().unwrap_or(none), seen)
    });
    told.collect()
}

/// One listed window, its facts read when asked; `now` is the desktop shown.
struct Look<'a> {
    x: &'a X,
    win: Window,
    now: Option<u32>,
}

impl Looks for Look<'_> {
    fn shown(&self) -> bool {
        self.x.viewable(self.win)
    }

    fn ours(&self) -> bool {
        self.x.ours(self.win)
    }

    /// The desktop, and the panels, which no pick takes either, as on Windows.
    fn desktop(&self) -> bool {
        let kinds = self.x.longs(self.win, self.x.atoms.kind);
        let untypable = &self.x.atoms.untypable;
        kinds.is_ok_and(|all| all.iter().any(|k| untypable.contains(k)))
    }

    fn minimised(&self) -> bool {
        let states = self.x.longs(self.win, self.x.atoms.state);
        states.is_ok_and(|all| all.contains(&self.x.atoms.hidden))
    }

    /// X11 marks none as a tool; a panel reads as the desktop above.
    fn tool(&self) -> bool {
        false
    }

    /// Only windows no window manager lists let clicks through, and none of those is asked about.
    fn through(&self) -> bool {
        false
    }

    /// On another desktop than the one shown, unless it is on every one.
    fn cloaked(&self) -> bool {
        let on = self.x.longs(self.win, self.x.atoms.on_desktop);
        let on = on.ok().and_then(|d| d.first().copied());
        let away = |(on, now)| on != now && on != self.x.table.ewmh.every;
        on.zip(self.now).is_some_and(away)
    }
}
