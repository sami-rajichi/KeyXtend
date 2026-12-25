//! The ground's window. It lives on a thread of its own, so it answers the mouse while the steps wait; it holds no
//! title and no border, goes with the run, and ends it when Esc is pressed on it.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use kx_module_api::ports::Rect;
use kx_theme::Rgba;
use spike_core::clock::now_us;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, GetMessageW, IDC_ARROW, LoadCursorW, MSG, PostMessageW,
    RegisterClassW, SW_SHOWNA, ShowWindow, WINDOW_EX_STYLE, WM_CLOSE, WNDCLASSW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::Surface;
use super::answer::{Shared, answer, renew, serve};
use crate::shots::area;
use crate::shots::desk::Desk;
use crate::shots::letters::ready::Ready;
use crate::shots::note::Note;
use crate::shots::paint::{Colours, part};

/// The window's class, and its title, which nobody sees: the app takes only a window with one for the program the user types
/// in, whose language it keeps while its Settings is in front.
const CLASS: PCWSTR = w!("kx-gates-ground");
const TITLE: PCWSTR = w!("kx-gates shots");

/// The open ground; dropping it closes the window.
pub struct Ground {
    shared: Arc<Shared>,
    /// The window, as a number that crosses threads.
    window: isize,
    thread: Option<JoinHandle<()>>,
}

impl Ground {
    /// Opens it over `area`, the whole screen, all `paper` with `note` in `ink`; it does not take the front by itself.
    pub fn open(area: Rect, (paper, ink): (Rgba, Rgba), note: Note) -> Result<Self, String> {
        Self::with(area, Surface::new(area, (paper, ink), note), true)
    }

    /// `open` with `surface` on it, or the same window without ever showing it, for a test.
    fn with(area: Rect, surface: Surface, shows: bool) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            area,
            surface: Mutex::new(surface),
        });
        let (told, hears) = channel();
        let of = Arc::clone(&shared);
        let thread = std::thread::spawn(move || live(of, shows, &told));
        let window = hears
            .recv()
            .map_err(|_| "the ground's thread ended".to_string())??;
        Ok(Self {
            shared,
            window,
            thread: Some(thread),
        })
    }

    /// Its window.
    pub fn hwnd(&self) -> HWND {
        HWND(std::ptr::with_exposed_provenance_mut(
            self.window.cast_unsigned(),
        ))
    }

    /// Lays a scene's desk out on it.
    pub fn lay(&self, desk: Desk, colours: Colours, letters: Ready) -> Result<(), String> {
        self.shared
            .surface()
            .lay(desk, colours, letters, now_us())?;
        renew(self.hwnd(), None);
        Ok(())
    }

    /// Draws itself again, so the screen has something new to hand over.
    pub fn renew(&self) {
        renew(self.hwnd(), None);
    }

    /// Fails once the run must end.
    pub fn check(&self) -> Result<(), String> {
        self.shared.surface().ends.clone().map_or(Ok(()), Err)
    }

    /// When the menu last opened in this scene.
    pub fn opened_us(&self) -> Option<i64> {
        self.shared.surface().opened_us()
    }

    /// Each desk it showed since the scene began, with the time it began.
    pub fn log(&self) -> Vec<(i64, Desk)> {
        self.shared.surface().log().to_vec()
    }

    /// Its picture as it is now in the box `r` of the screen, blue, green, red and one more byte to a pixel; none for a
    /// box that it does not hold.
    pub fn picture(&self, r: Rect) -> Option<Vec<u8>> {
        let area = self.shared.area;
        let own = area::holds(area, r).then(|| area::within(r, area))?;
        Some(part(self.shared.surface().canvas(), own))
    }

    /// What `f` reads from the desk as it is now.
    pub fn desk<T>(&self, f: impl FnOnce(&Desk) -> T) -> Option<T> {
        self.shared.surface().desk().map(f)
    }
}

impl Drop for Ground {
    #[allow(unsafe_code, reason = "Asks our own window to close.")]
    fn drop(&mut self) {
        // SAFETY: a message to our own window; a window that is gone only gives an error.
        let asked = unsafe { PostMessageW(Some(self.hwnd()), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        if let (Ok(()), Some(thread)) = (asked, self.thread.take()) {
            let _ = thread.join();
        }
    }
}

/// The thread of the window that shows `shared`: makes it, tells its number, and serves it until it closes.
#[allow(unsafe_code, reason = "A plain message loop of our own window.")]
fn live(shared: Arc<Shared>, shows: bool, told: &Sender<Result<isize, String>>) {
    let area = shared.area;
    serve(shared);
    let made = make(area, shows);
    let open = made.is_ok();
    if told.send(made).is_err() || !open {
        return;
    }
    let mut msg = MSG::default();
    // SAFETY: a plain message loop into a local; it ends with the window.
    unsafe {
        while GetMessageW(&raw mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&raw const msg);
        }
    }
}

/// Makes the window over `area` and, when it `shows`, shows it without taking the front.
#[allow(unsafe_code, reason = "Registers our class and makes our window.")]
fn make(area: Rect, shows: bool) -> Result<isize, String> {
    let fail = |e: windows::core::Error| format!("the ground did not open: {e}");
    // SAFETY: plain calls; the class and its name outlive them, and a class made before still serves.
    unsafe {
        let module = GetModuleHandleW(None).map_err(fail)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(fail)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&raw const class);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            TITLE,
            WS_POPUP,
            area.x,
            area.y,
            area.w,
            area.h,
            None,
            None,
            Some(module.into()),
            None,
        )
        .map_err(fail)?;
        if shows {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        }
        Ok(hwnd.0.expose_provenance().cast_signed())
    }
}

#[cfg(test)]
mod tests {
    use kx_platform_windows::keys::TAG;
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_KEYDOWN, WM_RBUTTONUP};

    use super::*;
    use crate::shots::desk::tests::desk;
    use crate::shots::letters::Blocks;
    use crate::shots::paint::PIXEL;
    use crate::shots::stage::goes_on;
    use crate::shots::table::{Kind, Spot};
    use crate::{win, winfind};

    /// Sends the hidden window a message as Windows does.
    #[allow(unsafe_code, reason = "A message to our own hidden window.")]
    fn send(g: &Ground, msg: u32, w: usize, l: isize) {
        // SAFETY: our own window, whose thread serves it; the message carries no address.
        unsafe { SendMessageW(g.hwnd(), msg, Some(WPARAM(w)), Some(LPARAM(l))) };
    }

    #[test]
    fn the_window_opens_the_menu_ends_on_esc_and_goes_when_dropped() {
        assert_ne!(TAG, 0, "a key without a tag is the owner's");
        let area = area::rect(0, 0, 1000, 600);
        let empty = Surface::new(area, (Rgba::WHITE, Rgba::BLACK), Note::default());
        let g = Ground::with(area, empty, false).expect("opens");
        assert!(
            !win::title(g.hwnd()).is_empty(),
            "else the app looks past it"
        );
        let desk = desk("en", &[(Kind::File, "file", [0.5, 0.5])]);
        let words = desk.texts();
        let ready = Ready::of(words, &Blocks(8)).expect("set");
        let colours = Colours {
            ground: Rgba::WHITE,
            ink: Rgba::BLACK,
            sheet: Rgba::WHITE,
            folder: Rgba::WHITE,
        };
        g.lay(desk, colours, ready).expect("laid");
        send(&g, WM_RBUTTONUP, 0, (300 << 16) + 500);
        let menu = g
            .desk(|d| d.whole_of(&Spot::Menu))
            .flatten()
            .expect("a menu");
        assert_eq!((menu.x, menu.y), (500, 300));
        assert!(g.opened_us().is_some() && g.check().is_ok());
        let sheet = g.picture(area::rect(495, 290, 10, 5)).expect("on it");
        assert_eq!(sheet.len(), 10 * 5 * PIXEL);
        assert!(g.picture(area::rect(995, 290, 10, 5)).is_none());
        send(&g, WM_KEYDOWN, usize::from(VK_ESCAPE.0), 0);
        assert!(g.check().expect_err("Esc").contains("Esc"));
        assert!(goes_on(&g).is_err(), "nothing more is kept of a scene");
        let window = g.hwnd();
        drop(g);
        assert!(!winfind::exists(window));
    }
}
