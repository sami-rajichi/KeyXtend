//! An app's icon from its window, no file parsed: the icon the window hands (`WM_GETICON`) or its class's, drawn
//! square over black and over white, which give back its straight colours and alpha.

use std::time::Duration;

use kx_module_api::ports::{BGRX_BYTES, Pixels};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLACKNESS, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HBITMAP, HDC, PatBlt, ROP_CODE,
    ReleaseDC, SelectObject, WHITENESS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DrawIconEx, GCLP_HICON, GCLP_HICONSM, GET_CLASS_LONG_INDEX, GetClassLongPtrW, HICON,
    ICON_BIG, ICON_SMALL2, SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT, SendMessageTimeoutW, WM_GETICON,
};

use super::pixels;

/// Bits in one drawn pixel: `BGRX_BYTES` bytes.
#[allow(
    clippy::cast_possible_truncation,
    reason = "A pixel's few bytes of bits fit a u16."
)]
const BITS: u16 = (BGRX_BYTES * u8::BITS as usize) as u16;
/// Colour planes; a bitmap always has one.
const PLANES: u16 = 1;

/// The icon of `window`, `px` square: the one it hands within `wait`, else its class's; `None` when it has none.
pub(super) fn read(window: HWND, wait: Option<Duration>, px: u32) -> Option<Pixels> {
    if window.is_invalid() {
        return None;
    }
    let handed = wait.and_then(|w| {
        [ICON_BIG, ICON_SMALL2]
            .into_iter()
            .find_map(|kind| asked(window, kind, w))
    });
    let icon = handed.or_else(|| {
        [GCLP_HICON, GCLP_HICONSM]
            .into_iter()
            .find_map(|i| class(window, i))
    })?;
    draw(icon, px)
}

/// The icon of `kind` that `window` hands within `wait`; it carries no pointer, so a bad answer only fails the draw.
#[allow(
    unsafe_code,
    reason = "Asks another program's window for its icon, for a bounded time."
)]
fn asked(window: HWND, kind: u32, wait: Duration) -> Option<HICON> {
    let mut answer = 0usize;
    let flags = SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT;
    let ms = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
    let wparam = WPARAM(usize::try_from(kind).ok()?);
    // SAFETY: the message carries no pointer, the answer goes into a local, and the wait ends after `ms` at most.
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            WM_GETICON,
            wparam,
            LPARAM(0),
            flags,
            ms,
            Some(&raw mut answer),
        )
    };
    (sent.0 != 0 && answer != 0).then(|| HICON(std::ptr::without_provenance_mut(answer)))
}

/// The icon `index` names in `window`'s class; `None` when it has none.
#[allow(unsafe_code, reason = "A plain class query.")]
fn class(window: HWND, index: GET_CLASS_LONG_INDEX) -> Option<HICON> {
    // SAFETY: a plain query; a gone window or no icon gives 0.
    let value = unsafe { GetClassLongPtrW(window, index) };
    (value != 0).then(|| HICON(std::ptr::without_provenance_mut(value)))
}

/// `icon` drawn `px` square as straight RGBA; `None` when Windows will not draw it or it draws nothing.
pub(super) fn draw(icon: HICON, px: u32) -> Option<Pixels> {
    let canvas = Canvas::new(i32::try_from(px).ok()?)?;
    let black = canvas.paint(icon, BLACKNESS)?;
    let white = canvas.paint(icon, WHITENESS)?;
    pixels(&black, &white, px, px)
}

/// A square bitmap like the screen's, with a memory DC to draw on; all freed once when dropped.
struct Canvas {
    screen: HDC,
    mem: HDC,
    map: HBITMAP,
    side: i32,
}

impl Canvas {
    /// A `side` square canvas; `None` when Windows will not make one.
    #[allow(unsafe_code, reason = "Makes a DC and a bitmap of our own.")]
    fn new(side: i32) -> Option<Self> {
        // SAFETY: plain calls; `drop` frees each handle once, and freeing a null one does nothing.
        let canvas = unsafe {
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let map = CreateCompatibleBitmap(screen, side, side);
            Self {
                screen,
                mem,
                map,
                side,
            }
        };
        let made = !canvas.mem.is_invalid() && !canvas.map.is_invalid();
        made.then_some(canvas)
    }

    /// The icon drawn over a canvas filled by `fill`, as raw 32-bit pixels, top row first.
    #[allow(
        unsafe_code,
        reason = "Draws an icon on our own bitmap and copies its pixels out."
    )]
    fn paint(&self, icon: HICON, fill: ROP_CODE) -> Option<Vec<u8>> {
        let side = self.side;
        let rows = u32::try_from(side).ok()?;
        let wide = usize::try_from(side).ok()?;
        let mut out = vec![0u8; wide.checked_mul(wide)?.checked_mul(BGRX_BYTES)?];
        let mut info = top_down(side);
        // SAFETY: our own DC and bitmap; a refused select draws nothing, and the bitmap is deselected before GetDIBits,
        // which writes `rows` rows of `side` 32-bit pixels, exactly `out`'s length. A bad icon handle only fails the draw.
        let (drawn, read) = unsafe {
            let old = SelectObject(self.mem, self.map.into());
            if old.is_invalid() {
                return None;
            }
            let filled = PatBlt(self.mem, 0, 0, side, side, fill).as_bool();
            let drawn = DrawIconEx(self.mem, 0, 0, icon, side, side, 0, None, DI_NORMAL).is_ok();
            SelectObject(self.mem, old);
            let bits = Some(out.as_mut_ptr().cast());
            let read = GetDIBits(
                self.mem,
                self.map,
                0,
                rows,
                bits,
                &raw mut info,
                DIB_RGB_COLORS,
            );
            (filled && drawn, read)
        };
        (drawn && u32::try_from(read).is_ok_and(|n| n == rows)).then_some(out)
    }
}

impl Drop for Canvas {
    #[allow(unsafe_code, reason = "Frees our own DC and bitmap.")]
    fn drop(&mut self) {
        // SAFETY: handles `new` made, each freed once; the bitmap is never selected when this runs.
        unsafe {
            let _ = DeleteObject(self.map.into());
            let _ = DeleteDC(self.mem);
            let _ = ReleaseDC(None, self.screen);
        }
    }
}

/// A `side` square 32-bit bitmap, top row first.
fn top_down(side: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or(u32::MAX),
            biWidth: side,
            // A negative height puts the top row first.
            biHeight: side.saturating_neg(),
            biPlanes: PLANES,
            biBitCount: BITS,
            biCompression: BI_RGB.0,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tray::win::icon::Icon;
    use kx_platform::ui::TrayImage;

    /// Straight RGBA: opaque red, clear, white at alpha 128 and opaque blue.
    const PICTURE: [u8; 16] = [
        255, 0, 0, 255, 0, 0, 0, 0, 255, 255, 255, 128, 0, 0, 255, 255,
    ];

    /// The test picture as an icon of our own.
    fn icon() -> Icon {
        Icon::new(&TrayImage::new(2, 2, PICTURE.to_vec()).unwrap()).unwrap()
    }

    #[test]
    fn an_icon_draws_back_to_its_straight_colours_and_alpha() {
        let icon = icon();
        let drawn = draw(icon.handle(), 2).unwrap();
        let got = drawn.rgba().expose();
        let near = got.iter().zip(PICTURE).all(|(&g, w)| g.abs_diff(w) <= 2);
        assert!(near, "{got:?} against {PICTURE:?}");
    }

    /// An icon side a list may ask for.
    const PX: u32 = 48;

    #[test]
    fn an_icon_is_drawn_at_the_side_asked_whatever_its_own() {
        let icon = icon();
        let drawn = draw(icon.handle(), PX).unwrap();
        assert_eq!((drawn.width(), drawn.height()), (PX, PX));
    }

    #[test]
    fn no_icon_draws_nothing() {
        assert!(draw(HICON::default(), PX).is_none());
    }
}
