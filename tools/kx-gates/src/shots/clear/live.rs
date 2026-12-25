//! The check for foreign windows on the real screen; it names a window by its class and program, never by its title.
//! `EnumWindows` leaves out Windows' own layers (notifications, volume and network, the input switch, Start, the
//! taskbar's previews), so the windows are also walked one by one, which finds those too.

use std::collections::HashSet;

use kx_module_api::ports::Rect;
use serde_json::{Value, json};
use windows::Win32::Foundation::{ERROR_INVALID_WINDOW_HANDLE, HWND, SetLastError, WIN32_ERROR};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, IsWindowVisible};
use windows::core::PCWSTR;

use super::{Facts, Found, Lists, look};
use crate::shots::area;
use crate::shots::moment::Miss;
use crate::win;

/// How often the walk starts again when a window went under it; the last one counts as it is.
const WALKS: usize = 3;

/// Our windows: the ground and the processes whose windows may lie in a box.
#[derive(Debug, Clone)]
pub struct Ours {
    /// The ground's window, as a number that crosses threads.
    pub ground: isize,
    /// The test build and this program.
    pub pids: Vec<u32>,
}

/// What comes after a window in the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// This one.
    Window(HWND),
    /// Nothing: it was the last.
    End,
    /// Nobody can say, as it is gone.
    Lost,
}

/// The window under `last`, or the top one of the whole screen.
#[allow(
    unsafe_code,
    reason = "A plain query; the error says whether `last` is still there."
)]
fn next(last: Option<HWND>) -> Next {
    // SAFETY: plain calls; a handle that is gone gives an error.
    let found = unsafe {
        SetLastError(WIN32_ERROR(0));
        FindWindowExW(None, last, PCWSTR::null(), PCWSTR::null())
    };
    match found {
        Ok(w) => Next::Window(w),
        Err(e) if e.code() == ERROR_INVALID_WINDOW_HANDLE.to_hresult() => Next::Lost,
        Err(_) => Next::End,
    }
}

/// One walk through every window from the top, and whether it came to the end.
fn walk() -> (Vec<HWND>, bool) {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    loop {
        match next(found.last().copied()) {
            // One that comes again was moved down while the walk went on, so the walk would go round.
            Next::Window(w) if seen.insert(win::key(w)) => found.push(w),
            Next::End => return (found, true),
            Next::Window(_) | Next::Lost => return (found, false),
        }
    }
}

/// Every window of the screen with Windows' own layers, the top one first.
fn every() -> Vec<HWND> {
    let mut last = Vec::new();
    for _ in 0..WALKS {
        let (found, whole) = walk();
        last = found;
        if whole {
            break;
        }
    }
    last
}

/// The program and box of `w`; none when nobody can see it.
#[allow(unsafe_code, reason = "A plain query.")]
fn facts(w: HWND) -> Option<Facts> {
    // SAFETY: a plain query; any handle value is allowed.
    let shows = unsafe { IsWindowVisible(w) }.as_bool();
    let area = area::from_win(&win::rect(w).ok().filter(|_| shows)?);
    let there = area.w > 0 && area.h > 0 && !win::cloaked(w);
    there.then(|| Facts {
        pid: win::owner(w).0,
        area,
    })
}

/// The windows of the screen in both lists, as numbers.
struct Seen {
    desktop: Vec<isize>,
    every: Vec<isize>,
}

impl Seen {
    fn now() -> Self {
        let keys = |list: Vec<HWND>| list.into_iter().map(win::key).collect();
        Self {
            desktop: keys(win::all_windows()),
            every: keys(every()),
        }
    }

    fn lists(&self) -> Lists<'_, isize> {
        Lists {
            desktop: &self.desktop,
            every: &self.every,
        }
    }
}

/// The window of the number `key`.
fn of(key: isize) -> HWND {
    HWND(std::ptr::with_exposed_provenance_mut(key.cast_unsigned()))
}

/// Fails, naming what is there, unless only `ours` lie in `area` now. Another try helps against one of Windows' own layers
/// alone, such as a notification.
pub fn check(ours: &Ours, area: Rect) -> Result<(), Miss> {
    let seen = Seen::now();
    let found = look(
        seen.lists(),
        ours.ground,
        |k| facts(of(k)),
        &ours.pids,
        area,
    );
    match found {
        Found::Ours => Ok(()),
        Found::Foreign(w) => Err(Miss {
            why: format!(
                "{} lies in the box to copy, so nothing more is copied: close it, then run again",
                win::describe(of(w))
            ),
            again: seen.lists().layers().any(|layer| layer == w),
        }),
        Found::Open => Err(Miss::end(
            "the ground does not lie under the whole box, so nothing is copied",
        )),
    }
}

/// One of Windows' own layers that lies on the ground of `ours` now, such as a notification.
pub fn layer(ours: &Ours) -> Option<String> {
    let ground = facts(of(ours.ground))?.area;
    let there = |w: &isize| facts(of(*w)).is_some_and(|f| area::meet(f.area, ground).is_some());
    let found = Seen::now().lists().layers().find(there);
    found.map(|w| win::describe(of(w)))
}

/// Every window one can see now, the top one first, by class, program and box, and which are Windows' own layers; it
/// takes nothing and touches nothing.
pub fn told() -> Value {
    let began = std::time::Instant::now();
    let (desktop, every) = (win::all_windows(), every());
    let on_desktop: HashSet<isize> = desktop.iter().map(|w| win::key(*w)).collect();
    let layer = |w: &HWND| !on_desktop.contains(&win::key(*w));
    let seen: Vec<(HWND, Rect)> = every
        .iter()
        .filter_map(|w| Some((*w, facts(*w)?.area)))
        .collect();
    let took = began.elapsed();
    let line = |(w, r): &(HWND, Rect)| json!({ "window": win::describe(*w), "box": [r.x, r.y, r.w, r.h], "layer": layer(w) });
    json!({
        "listed": every.len(), "layers": every.iter().filter(|w| layer(w)).count(),
        "took_us": u64::try_from(took.as_micros()).unwrap_or(u64::MAX),
        "seen": seen.iter().map(line).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_is_gone_is_told_apart_from_the_end_of_the_walk() {
        let gone = HWND(std::ptr::without_provenance_mut(usize::MAX - 1));
        assert_eq!(next(Some(gone)), Next::Lost);
        let last = every().last().copied().expect("a window");
        assert_ne!(next(Some(last)), Next::Window(last));
    }

    #[test]
    fn the_walk_finds_all_that_the_desktops_list_holds() {
        // Other programs open and close windows meanwhile, so only those that were there before and after count.
        let keys = |list: Vec<HWND>| list.into_iter().map(win::key).collect::<HashSet<_>>();
        let whole = (0..WALKS * WALKS).any(|_| {
            let before = keys(win::all_windows());
            let found = keys(every());
            let after = keys(win::all_windows());
            before.intersection(&after).all(|w| found.contains(w))
        });
        assert!(whole);
    }

    #[test]
    fn the_listing_names_a_window_by_class_and_program_alone() {
        let told = told();
        let seen = told["seen"].as_array().expect("a list");
        for w in seen {
            let name = w["window"].as_str().expect("a name");
            assert!(name.starts_with('[') && name.contains("] of "), "{name}");
            assert_eq!(w.as_object().map(serde_json::Map::len), Some(3));
        }
    }
}
