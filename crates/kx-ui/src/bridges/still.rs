//! A pointer that lies still on a window whose hovers only show counts as gone after a while, so no tip and no lit key
//! stays behind where the system does not tell that the pointer left. Debug builds can move a pointer, for tests.

use cxx::UniquePtr;
#[cfg(debug_assertions)]
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
mod ffi {
    // SAFETY: `still.h` declares exactly these items with these types; QString is cxx-qt-lib's own binding. `still_new`
    // makes nothing off the thread of Qt's app object, and the test calls `point_at` on that thread too.
    unsafe extern "C++" {
        include!("kx-ui/cpp/still.h");
        include!("cxx-qt-lib/qstring.h");
        /// Qt string.
        type QString = cxx_qt_lib::QString;

        /// Tells a window that asks for it that a pointer still on it for a while left.
        #[namespace = "kxui"]
        type Still;

        /// Counts a pointer still for `ms` as gone; null before Qt's app object, or off its thread.
        #[namespace = "kxui"]
        fn still_new(ms: u64) -> UniquePtr<Still>;

        /// Tells the window titled `title` of a move to `x`, `y`, or with `click` of the left button there, going down
        /// when `held`, else up; false with no such window.
        #[cfg(debug_assertions)]
        #[namespace = "kxui"]
        fn point_at(title: &QString, x: i32, y: i32, click: bool, held: bool) -> bool;
    }
}

/// While it lives, a pointer still for a while on a window that asks for it, by `hoverEnds: true` in its QML, counts as
/// gone until its next move or click.
pub struct Still {
    _still: UniquePtr<ffi::Still>,
}

impl Still {
    /// Counts a pointer still for `ms` as gone; `None` before Qt's app object exists, or off its thread.
    #[must_use]
    pub fn after(ms: u64) -> Option<Self> {
        Some(ffi::still_new(ms))
            .filter(|s| !s.is_null())
            .map(|s| Self { _still: s })
    }
}

/// Tells the window titled `title`, as the system would, of a move to `x`, `y`, or with `click` of the left button there,
/// going down when `held`, else up; false with no such window. Debug builds only, for tests.
#[cfg(debug_assertions)]
#[must_use]
pub fn point_at(title: &str, x: i32, y: i32, click: bool, held: bool) -> bool {
    ffi::point_at(&QString::from(title), x, y, click, held)
}
