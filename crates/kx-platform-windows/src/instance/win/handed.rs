//! A command handed to the running copy, as it waits for its answer: the later copy keeps a property on the command
//! window, and the running copy takes it away to answer. Windows itself keeps a window's properties, so a window whose
//! thread hangs still shows them, and a copy at another level can read them.

use std::time::Duration;

use kx_platform::ui::{Answer, Handed, Reply, UiError};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::core::PCWSTR;

use super::super::{ANSWERS, ASKED_HEAD, asked_name};
use super::end::{end_at, owner_of};
use crate::wide;
use crate::window::prop;

/// What a property of ours holds; any number but 0 serves.
const SET: usize = 1;

/// Marks the command window `window` of a copy that answers; an older version's has no such mark.
pub(super) fn mark(window: HWND) {
    let name = wide(ANSWERS);
    if let Err(e) = prop::put(window, PCWSTR(name.as_ptr()), SET) {
        tracing::warn!(error = %e, "a later copy cannot see that this one answers");
    }
}

/// Removes the mark before `window` goes, then what the later copies that still wait keep on it. The mark goes first,
/// so none of them reads that as its answer.
pub(super) fn unmark(window: HWND) {
    let name = wide(ANSWERS);
    prop::clear(window, PCWSTR(name.as_ptr()));
    prop::clear_all(window, ASKED_HEAD);
}

/// True while `window` holds the mark.
fn marked(window: HWND) -> bool {
    let name = wide(ANSWERS);
    prop::value(window, PCWSTR(name.as_ptr())) != 0
}

/// The answer on our command window `window` to the copy whose process id `asker` holds, which any thread may give; an
/// older copy's 0 waits for none.
pub(super) fn answer(window: HWND, asker: LPARAM) -> Answer {
    let window = window.0.addr();
    Answer::new(move || {
        if let Ok(pid) = u32::try_from(asker.0) {
            let (window, name) = (std::ptr::without_provenance_mut(window), asked_name(pid));
            prop::clear(HWND(window), PCWSTR(wide(&name).as_ptr()));
        }
    })
}

/// A command on its way to the command window of the running copy.
pub(super) struct WinHanded {
    window: HWND,
    /// The process behind the window when it was found.
    pid: Option<u32>,
    /// The property that waits for the answer, UTF-16 with a null; none for an older version, which gives none.
    asked: Option<Vec<u16>>,
}

impl WinHanded {
    /// Readies `window` for this copy's command; where no answer can be waited for, the command counts as taken.
    pub(super) fn to(window: HWND) -> Self {
        let name = wide(&asked_name(std::process::id()));
        let asked = marked(window) && prop::put(window, PCWSTR(name.as_ptr()), SET).is_ok();
        Self {
            window,
            pid: owner_of(window),
            asked: asked.then_some(name),
        }
    }

    /// What this copy posts with its command, so the answer finds its property.
    pub(super) fn asker() -> LPARAM {
        LPARAM(isize::try_from(std::process::id()).unwrap_or_default())
    }

    /// True while the window is still that process's.
    fn there(&self) -> bool {
        self.pid.is_some() && owner_of(self.window) == self.pid
    }
}

impl Handed for WinHanded {
    fn reply(&mut self) -> Reply {
        let Some(name) = &self.asked else {
            return Reply::Taken;
        };
        // Read first, as a window that goes loses its mark, then its properties.
        let waits = prop::value(self.window, PCWSTR(name.as_ptr())) != 0;
        match (self.there(), waits) {
            (true, true) => Reply::Waiting,
            (true, false) if marked(self.window) => Reply::Taken,
            _ => Reply::Gone,
        }
    }

    fn end(&self, wait: Duration) -> Result<(), UiError> {
        if !self.there() {
            return Err(UiError::NoWindow);
        }
        end_at(self.window, wait)
    }
}

impl Drop for WinHanded {
    /// Leaves no property behind on a window that never answered.
    fn drop(&mut self) {
        if let Some(name) = &self.asked {
            prop::clear(self.window, PCWSTR(name.as_ptr()));
        }
    }
}
