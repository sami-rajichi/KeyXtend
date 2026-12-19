//! Where a strip goes: by the lines of a selection, by a caret, or by the keyboard when the app hides its place
//! (ADR-0099, ADR-0106).

use kx_module_api::ports::{Rect, SelSpot, StripSpot};

/// Where the strip of `spot`'s selection goes; `None` with no text, or no line box from an app that did not hide its
/// place. One box told serves as both; an app that hides its place gets the strip by the keyboard.
pub(super) fn lines(spot: SelSpot) -> Option<StripSpot> {
    if spot.selected && spot.unplaced {
        return Some(by_board(&spot));
    }
    let first = spot.first.or(spot.last)?;
    let last = spot.last.or(spot.first)?;
    let line = StripSpot {
        first,
        last,
        screen: spot.screen,
        board: false,
    };
    spot.selected.then_some(line)
}

/// Where Paste goes at `spot`'s bare caret: by its box, or by the keyboard when the app tells only its place in the
/// text; `None` when the app tells neither.
pub(super) fn by_caret(spot: &SelSpot) -> Option<StripSpot> {
    let boxed = spot.caret.map(|at| StripSpot {
        first: at,
        last: at,
        screen: spot.screen,
        board: false,
    });
    boxed.or_else(|| spot.offset.map(|_| by_board(spot)))
}

/// By the keyboard, on `spot`'s screen, as its app hides the place.
fn by_board(spot: &SelSpot) -> StripSpot {
    StripSpot {
        first: Rect::default(),
        last: Rect::default(),
        screen: spot.screen,
        board: true,
    }
}
