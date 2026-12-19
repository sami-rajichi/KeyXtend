//! Where a selection or a caret is, from the boxes an app tells: its first and last lines, whether a box may be trusted,
//! and the screen it lies on. Pure, so every system tests it.

use kx_module_api::ports::{Rect, Screen};

/// The lines of a selection's `first` and `last` characters, each across its whole box `all`, as an Arabic line runs
/// the other way; a selection on one line, or one whose characters tell no box, is `all` twice.
pub(super) fn lines(all: Rect, first: Option<Rect>, last: Option<Rect>) -> (Rect, Rect) {
    let (Some(first), Some(last)) = (first, last) else {
        return (all, all);
    };
    if (first.y..first.y.saturating_add(first.h)).contains(&middle(last)) {
        return (all, all);
    }
    let across = |c: Rect| Rect {
        x: all.x,
        w: all.w.max(0),
        ..c
    };
    (across(first), across(last))
}

/// The box `screen` an app told, when it may be trusted: it has a height, and on Wayland it differs from the `window`
/// box, as an app that knows no screen place tells its window place twice.
pub(super) fn placed(screen: Option<Rect>, window: Option<Rect>, wayland: bool) -> Option<Rect> {
    let found = screen.filter(|r| r.h > 0)?;
    let true_place = !wayland || window.is_some_and(|w| w != found);
    true_place.then_some(found)
}

/// A caret's box: its own character's, else the whole character `before` it, whose edge it stands at either way.
pub(super) fn caret(own: Option<Rect>, before: Option<Rect>) -> Option<Rect> {
    own.or(before)
}

/// The screen that holds the middle of `r`, else the primary one, else the first; with no `r`, the primary one.
pub(crate) fn near(screens: &[Screen], r: Option<Rect>) -> Option<Screen> {
    let holds = |r: Rect| {
        let (x, y) = (r.x.saturating_add(r.w / 2), middle(r));
        move |s: &&Screen| {
            let a = s.rect;
            (a.x..right(a)).contains(&x) && (a.y..a.y.saturating_add(a.h)).contains(&y)
        }
    };
    let found = r.and_then(|r| screens.iter().find(holds(r)));
    found
        .or_else(|| screens.iter().find(|s| s.primary))
        .or_else(|| screens.first())
        .copied()
}

/// The right edge of `r`.
fn right(r: Rect) -> i32 {
    r.x.saturating_add(r.w)
}

/// The height at the middle of `r`.
fn middle(r: Rect) -> i32 {
    r.y.saturating_add(r.h / 2)
}
