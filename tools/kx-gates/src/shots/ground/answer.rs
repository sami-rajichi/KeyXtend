//! How the ground's window answers: it draws the surface, hands the mouse to the desk and notes Esc. All of it runs on
//! the window's own thread.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kx_module_api::ports::{Point, Rect};
use kx_platform_windows::keys::TAG;
use spike_core::clock::now_us;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, DIB_RGB_COLORS, EndPaint, HDC,
    InvalidateRect, PAINTSTRUCT, SetDIBitsToDevice,
};
use windows::Win32::System::SystemServices::{MK_CONTROL, MK_SHIFT};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, GetMessageExtraInfo, IDC_ARROW, IDC_IBEAM, LoadCursorW,
    PostQuitMessage, SetCursor, WM_CLOSE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR,
};

use super::{Surface, on_screen};
use crate::shots::desk::{Desk, Mods};
use crate::shots::paint::Canvas;
use crate::win::size32;

/// Why a run ends when Esc reaches the ground.
const ESC: &str = "Esc was pressed, so the run stopped";

/// What the window's thread and the steps share.
pub struct Shared {
    /// The window's box on the screen.
    pub area: Rect,
    /// What it shows.
    pub surface: Mutex<Surface>,
}

thread_local! {
    /// What this thread's window shows.
    static HERE: RefCell<Option<Arc<Shared>>> = const { RefCell::new(None) };
}

impl Shared {
    /// What it shows; a panic elsewhere never blocks the clean-up.
    pub fn surface(&self) -> MutexGuard<'_, Surface> {
        self.surface.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Has this thread's window show `shared`.
pub fn serve(shared: Arc<Shared>) {
    HERE.with(|h| *h.borrow_mut() = Some(shared));
}

/// Has the window draw `part` again, or all of it.
#[allow(unsafe_code, reason = "Marks our own window for drawing.")]
pub fn renew(hwnd: HWND, part: Option<Rect>) {
    let part = part.map(|r| RECT {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    });
    // SAFETY: our own window and a local that outlives the call.
    let _ = unsafe { InvalidateRect(Some(hwnd), part.as_ref().map(std::ptr::from_ref), false) };
}

/// The point of a mouse message, in the window's own pixels; past the left or upper edge it is below zero.
fn point(l: LPARAM) -> (i32, i32) {
    let [x, more_x, y, more_y, ..] = l.0.to_le_bytes();
    let side = |low, high| i32::from(i16::from_le_bytes([low, high]));
    (side(x, more_x), side(y, more_y))
}

/// The keys held during mouse message `w`.
fn mods(w: WPARAM) -> Mods {
    let held = |key: u32| usize::try_from(key).is_ok_and(|k| w.0 & k != 0);
    Mods {
        ctrl: held(MK_CONTROL.0),
        shift: held(MK_SHIFT.0),
    }
}

/// Lets the desk answer mouse message `l` and draws what changed.
fn act(hwnd: HWND, l: LPARAM, f: impl FnOnce(&mut Desk, Point)) {
    HERE.with(|h| {
        if let Some(shared) = h.borrow().as_ref() {
            let at = on_screen(shared.area, point(l));
            let part = shared.surface().answer(now_us(), |d| f(d, at));
            if part.w > 0 {
                renew(hwnd, Some(part));
            }
        }
    });
}

/// Shows the thin pointer over the line of text at the place of mouse message `l`, and the arrow elsewhere; also while the
/// button is held, when Windows asks for none.
#[allow(unsafe_code, reason = "Shows one of Windows' own shared pointers.")]
fn show(l: LPARAM) {
    HERE.with(|h| {
        let Some(shared) = h.borrow().clone() else {
            return;
        };
        let at = on_screen(shared.area, point(l));
        let beam = shared.surface().desk().is_some_and(|d| d.beam(at));
        // SAFETY: shared system pointers need no release; the call sets the pointer over our own window.
        unsafe {
            if let Ok(shape) = LoadCursorW(None, if beam { IDC_IBEAM } else { IDC_ARROW }) {
                SetCursor(Some(shape));
            }
        }
    });
}

/// Notes that Esc was pressed, unless the product's engine sent it.
#[allow(unsafe_code, reason = "Reads the message's own tag.")]
fn esc() {
    // SAFETY: a plain query of the message being served.
    let tag = unsafe { GetMessageExtraInfo() }.0.cast_unsigned();
    if tag != TAG {
        HERE.with(|h| {
            if let Some(shared) = h.borrow().as_ref() {
                shared.surface().ends.get_or_insert_with(|| ESC.to_string());
            }
        });
    }
}

/// Draws `c` where the window asks for it.
#[allow(unsafe_code, reason = "Draws our picture on our own window.")]
fn draw(hwnd: HWND, c: &Canvas) {
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: our own window and a local that outlives both calls; Windows cuts the drawing to what it asked for.
    unsafe {
        let dc = BeginPaint(hwnd, &raw mut ps);
        lay(dc, c);
        let _ = EndPaint(hwnd, &raw const ps);
    }
}

/// Lays `c` on `dc` with its corner at zero.
#[allow(unsafe_code, reason = "Hands our picture to Windows.")]
fn lay(dc: HDC, c: &Canvas) {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size32::<BITMAPINFOHEADER>(),
            biWidth: c.w,
            biHeight: -c.h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let (wide, high) = (c.w.unsigned_abs(), c.h.unsigned_abs());
    let (bits, how) = (c.bgra.as_ptr().cast(), DIB_RGB_COLORS);
    // SAFETY: the canvas holds `wide` by `high` pixels of 4 bytes and outlives the call.
    unsafe {
        SetDIBitsToDevice(
            dc,
            0,
            0,
            wide,
            high,
            0,
            0,
            0,
            high,
            bits,
            &raw const info,
            how,
        )
    };
}

/// The window's procedure.
#[allow(
    unsafe_code,
    reason = "Windows calls it with our own window's messages."
)]
pub unsafe extern "system" fn answer(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        // The next move of the mouse sets the pointer.
        WM_ERASEBKGND | WM_SETCURSOR => return LRESULT(1),
        WM_PAINT => HERE.with(|h| {
            if let Some(shared) = h.borrow().as_ref() {
                draw(hwnd, shared.surface().canvas());
            }
        }),
        WM_LBUTTONDOWN => {
            // SAFETY: our own window, on its own thread.
            unsafe { SetCapture(hwnd) };
            act(hwnd, l, |d, p| d.press(p, mods(w)));
        }
        WM_LBUTTONUP => {
            // SAFETY: a plain call on the window's own thread.
            let _ = unsafe { ReleaseCapture() };
            act(hwnd, l, Desk::let_go);
        }
        WM_MOUSEMOVE => {
            act(hwnd, l, Desk::moved);
            show(l);
        }
        WM_RBUTTONUP => act(hwnd, l, Desk::menu_at),
        WM_KEYDOWN if w.0 == usize::from(VK_ESCAPE.0) => esc(),
        // SAFETY: our own window, on its own thread.
        WM_CLOSE => drop(unsafe { DestroyWindow(hwnd) }),
        // SAFETY: a plain call that ends this thread's loop.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        // SAFETY: passes the message on as it came.
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use kx_theme::Rgba;

    use super::*;
    use crate::shots::letters::gdi::Page;

    #[test]
    fn a_canvas_reaches_windows_the_right_way_up() {
        let page = Page::new(3, 2).expect("a page");
        let mut c = Canvas::new(3, 2, Rgba::WHITE);
        let red = Rgba {
            r: 200,
            g: 10,
            b: 20,
            a: 255,
        };
        c.lay(1, 0, red, 1.0);
        lay(page.dc(), &c);
        let colours = |bgra: &[u8]| -> Vec<[u8; 3]> {
            let (pixels, _) = bgra.as_chunks::<4>();
            pixels.iter().map(|p| [p[0], p[1], p[2]]).collect()
        };
        assert_eq!(colours(&page.pixels()), colours(&c.bgra));
    }

    #[test]
    fn a_mouse_messages_point_and_keys_read_as_windows_packs_them() {
        assert_eq!(point(LPARAM(0x012C_02BC)), (700, 300));
        let past = LPARAM(isize::try_from(0xFFFE_FFFD_u32).expect("fits"));
        assert_eq!(point(past), (-3, -2), "past the edge while held");
        let keys = |m: u32| mods(WPARAM(usize::try_from(m).expect("fits")));
        assert!(keys(MK_CONTROL.0).ctrl && !keys(MK_CONTROL.0).shift);
        assert!(keys(MK_SHIFT.0 | 1).shift);
        let from = Rect {
            x: 10,
            y: 20,
            w: 9,
            h: 9,
        };
        assert_eq!(on_screen(from, (-3, 2)), Point { x: 7, y: 22 });
    }
}
