//! The windows on the screen, the front one first, as the window server lists them (P15): by number, owner, layer and
//! box alone. No title is ever read, so no Screen Recording permission is asked.

use crate::screens::whole;
use kx_module_api::ports::Rect;
use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_graphics::{
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGNullWindowID, kCGWindowBounds,
    kCGWindowLayer, kCGWindowNumber, kCGWindowOwnerPID,
};
use std::process;

/// One window as Core Graphics describes it.
type Told = CFDictionary<CFString, CFType>;

/// The names of a box's sides (`CGRectCreateDictionaryRepresentation`).
const SIDES: [&str; 4] = ["X", "Y", "Width", "Height"];

/// A window on the screen.
pub(crate) struct Window {
    /// Its number.
    pub id: u32,
    /// The process that owns it.
    pub pid: i32,
    /// Its layer: 0 for an app's, higher for panels, menus, the Dock and our own.
    pub layer: i64,
    /// Its box, in the desktop's points.
    pub rect: Rect,
}

impl Window {
    /// True when it is ours.
    pub(crate) fn ours(&self) -> bool {
        ours(self.pid)
    }
}

/// True for this process.
pub(crate) fn ours(pid: i32) -> bool {
    u32::try_from(pid) == Ok(process::id())
}

/// Every window on the screen but the desktop's own.
pub(crate) fn shown() -> Vec<Window> {
    let seen = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(list) = CGWindowListCopyWindowInfo(seen, kCGNullWindowID) else {
        return Vec::new();
    };
    #[allow(
        unsafe_code,
        reason = "The list's element type, which its header names."
    )]
    // SAFETY: `CGWindow.h` says the array holds one dictionary per window, each with string keys.
    let list = unsafe { CFRetained::cast_unchecked::<CFArray<Told>>(list) };
    list.iter().filter_map(|told| read(&told)).collect()
}

/// The window `told` describes; `None` when a part is missing.
fn read(told: &Told) -> Option<Window> {
    #[allow(unsafe_code, reason = "The keys are Core Graphics' own constants.")]
    // SAFETY: the constants are set before any code runs and never change.
    let (number, owner, layer, bounds) = unsafe {
        (
            kCGWindowNumber,
            kCGWindowOwnerPID,
            kCGWindowLayer,
            kCGWindowBounds,
        )
    };
    let whole_of = |key: &CFString| told.get(key)?.downcast::<CFNumber>().ok()?.as_i64();
    Some(Window {
        id: u32::try_from(whole_of(number)?).ok()?,
        pid: i32::try_from(whole_of(owner)?).ok()?,
        layer: whole_of(layer)?,
        rect: rect(told.get(bounds)?.downcast::<CFDictionary>().ok()?)?,
    })
}

/// The box `sides` holds, each side a number under its name.
fn rect(sides: CFRetained<CFDictionary>) -> Option<Rect> {
    #[allow(unsafe_code, reason = "The box's own types, which its header names.")]
    // SAFETY: `CGGeometry.h` says a box's dictionary holds one number for each string in `SIDES`.
    let sides = unsafe { CFRetained::cast_unchecked::<CFDictionary<CFString, CFNumber>>(sides) };
    let [x, y, w, h] = SIDES.map(|side| sides.get(&CFString::from_static_str(side))?.as_f64());
    Some(Rect {
        x: whole(x?),
        y: whole(y?),
        w: whole(w?),
        h: whole(h?),
    })
}
