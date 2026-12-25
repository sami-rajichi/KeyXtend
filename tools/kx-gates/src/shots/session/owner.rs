//! What was the owner's before a run, put back when it ends, also after a fault or a panic: the pointer's place, the
//! window in front, the keyboard layout and Caps Lock.

use kx_module_api::ports::{LayoutId, Point};
use kx_platform_windows::{front, layouts, window};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_CAPITAL;

use crate::apps::Ctx;
use crate::out::say;
use crate::shots::pointer::live;
use crate::shots::stage::go_to;
use crate::{keys, keystate, win, winfind};

/// What of the PC a run borrows; tests have a made-up one.
pub trait Pc {
    /// Where the pointer is; none while it is hidden.
    fn pointer(&self) -> Option<Point>;
    /// Moves the pointer. The guard refuses it once the owner pressed a button, so it stays in the owner's hand then.
    fn go(&self, from: Point, to: Point);
    /// The window in front.
    fn front(&self) -> HWND;
    /// `window` is still there.
    fn there(&self, window: HWND) -> bool;
    /// Brings `window` to the front, unless the run must end: whether it is there.
    fn raise(&self, window: HWND) -> bool;
    /// Brings `window` back to the front in any case.
    fn raise_back(&self, window: HWND);
    /// The layout `window` types in.
    fn layout(&self, window: HWND) -> Option<LayoutId>;
    /// Asks `window` for the layout `to` and waits until it types in it.
    fn switch(&self, window: HWND, to: LayoutId) -> Result<(), String>;
    /// Caps Lock is on, read through our own `window` in front; none when it cannot be read.
    fn caps(&self, window: HWND) -> Option<bool>;
    /// Turns Caps Lock the other way, in any case.
    fn turn_caps(&self) -> Result<(), String>;
}

/// The real one.
#[derive(Clone, Copy)]
pub struct Real<'a>(pub &'a Ctx<'a>);

impl Pc for Real<'_> {
    fn pointer(&self) -> Option<Point> {
        live::now().map(|(at, _)| at)
    }

    fn go(&self, from: Point, to: Point) {
        let _ = go_to(&self.0.cfg.shots.time, from, to);
    }

    fn front(&self) -> HWND {
        window::foreground()
    }

    fn there(&self, window: HWND) -> bool {
        winfind::exists(window)
    }

    fn raise(&self, window: HWND) -> bool {
        win::front(window, &self.0.cfg.timing, &self.0.cfg.keys)
    }

    fn raise_back(&self, window: HWND) {
        win::front_back(window, &self.0.cfg.timing, &self.0.cfg.keys);
    }

    fn layout(&self, window: HWND) -> Option<LayoutId> {
        front::thread_layout(window).map(layouts::id)
    }

    fn switch(&self, window: HWND, to: LayoutId) -> Result<(), String> {
        layouts::ask(window, to).map_err(|e| format!("the layout: {e}"))?;
        let (max_ms, poll_ms) = (self.0.cfg.g8.layout_wait_ms, self.0.cfg.timing.poll_ms);
        let types = || (self.layout(window) == Some(to)).then_some(());
        win::poll_until(max_ms, poll_ms, types)
            .ok_or_else(|| format!("the layout did not change within {max_ms} ms"))
    }

    fn caps(&self, window: HWND) -> Option<bool> {
        keystate::caps_on(window).ok()
    }

    fn turn_caps(&self) -> Result<(), String> {
        keys::restore_combo(&[VK_CAPITAL.0])
    }
}

/// The pointer's place and the window in front, put back when dropped.
pub struct Before<P: Pc> {
    pc: P,
    pointer: Option<Point>,
    front: HWND,
}

impl<P: Pc> Before<P> {
    /// Notes them as they are.
    pub fn note(pc: P) -> Self {
        Self {
            pointer: pc.pointer(),
            front: pc.front(),
            pc,
        }
    }
}

impl<P: Pc> Drop for Before<P> {
    /// Brings the window back to the front and the pointer to its place.
    fn drop(&mut self) {
        if self.pc.there(self.front) {
            self.pc.raise_back(self.front);
        }
        if let (Some(from), Some(to)) = (self.pc.pointer(), self.pointer) {
            self.pc.go(from, to);
        }
    }
}

/// The layout of the ground, which is the one the session types in; the owner's comes back when dropped, and Caps Lock
/// goes off again when a scene that broke off left it on.
pub struct Tongue<P: Pc> {
    pc: P,
    ground: HWND,
    owner: LayoutId,
    caps: Option<bool>,
}

impl<P: Pc> Tongue<P> {
    /// Brings the window `ground` to the front and notes the layout it types in.
    pub fn note(pc: P, ground: HWND) -> Result<Self, String> {
        if !pc.raise(ground) {
            return Err("the ground did not come to the front".into());
        }
        let owner = pc.layout(ground);
        let owner = owner.ok_or("Windows does not name the layout in front, so nothing changed")?;
        Ok(Self {
            caps: pc.caps(ground),
            pc,
            ground,
            owner,
        })
    }

    /// Switches the session to `to` through the ground, which must be in front.
    pub fn speak(&self, to: LayoutId) -> Result<(), String> {
        if !self.pc.raise(self.ground) {
            let front = win::describe(self.pc.front());
            return Err(format!("{front} took the front"));
        }
        self.ask(to)
    }

    /// Has the ground type in `to`.
    fn ask(&self, to: LayoutId) -> Result<(), String> {
        if self.pc.layout(self.ground) == Some(to) {
            return Ok(());
        }
        self.pc.switch(self.ground, to)
    }
}

impl<P: Pc> Drop for Tongue<P> {
    fn drop(&mut self) {
        self.pc.raise_back(self.ground);
        let caps = self.pc.caps(self.ground);
        if self.caps == Some(false)
            && caps == Some(true)
            && let Err(e) = self.pc.turn_caps()
        {
            say!("Caps Lock is still on, so click it once: {e}");
        }
        if let Err(e) = self.ask(self.owner) {
            say!("your keyboard layout did not come back, so pick it again: {e}");
        }
    }
}

#[cfg(test)]
mod tests;
