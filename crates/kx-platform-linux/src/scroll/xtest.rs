//! The wheel on X11: `XTest` moves the pointer to the target, clicks the wheel's button and moves it back, in one write,
//! so nothing is seen of the trip.

use crate::x11::X;
use kx_module_api::ports::Point;
use x11rb::CURRENT_TIME;
use x11rb::cookie::VoidCookie;
use x11rb::protocol::xproto::{
    BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ConnectionExt as _, MOTION_NOTIFY_EVENT,
};
use x11rb::protocol::xtest::ConnectionExt as _;

/// `XTest`'s device for the core pointer.
const CORE: u8 = 0;
/// A motion to a place in the root, not by a distance.
const ABSOLUTE: u8 = 0;

/// One fake event: its kind, its detail and where it goes.
type Fake = (u8, u8, (i16, i16));

/// Clicks wheel button `button` `notches` times at `to`, the pointer going there from `from` and back; `None` when a
/// place is out of X11's range or the server did not take it.
pub(super) fn turn(x: &X, from: Point, to: Point, button: u8, notches: u32) -> Option<()> {
    for (kind, detail, (px, py)) in trip(from, to, button, notches)? {
        x.conn
            .xtest_fake_input(kind, detail, CURRENT_TIME, x.root, px, py, CORE)
            .map(VoidCookie::ignore_error)
            .ok()?;
    }
    x.reply(x.conn.get_input_focus()).ok().map(drop)
}

/// The trip's events, with no motion when the pointer is there already.
fn trip(from: Point, to: Point, button: u8, notches: u32) -> Option<Vec<Fake>> {
    let spot = |p: Point| Some((i16::try_from(p.x).ok()?, i16::try_from(p.y).ok()?));
    let (from, to) = (spot(from)?, spot(to)?);
    let moves = from != to;
    let mut events = Vec::new();
    if moves {
        events.push((MOTION_NOTIFY_EVENT, ABSOLUTE, to));
    }
    for _ in 0..notches {
        events.push((BUTTON_PRESS_EVENT, button, to));
        events.push((BUTTON_RELEASE_EVENT, button, to));
    }
    if moves {
        events.push((MOTION_NOTIFY_EVENT, ABSOLUTE, from));
    }
    Some(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWN: u8 = 5;

    #[test]
    fn a_trip_goes_turns_and_comes_back() {
        let (pad, app) = (Point { x: 900, y: 700 }, Point { x: 640, y: 492 });
        let (there, here) = ((640, 492), (900, 700));
        let want = vec![
            (MOTION_NOTIFY_EVENT, ABSOLUTE, there),
            (BUTTON_PRESS_EVENT, DOWN, there),
            (BUTTON_RELEASE_EVENT, DOWN, there),
            (BUTTON_PRESS_EVENT, DOWN, there),
            (BUTTON_RELEASE_EVENT, DOWN, there),
            (MOTION_NOTIFY_EVENT, ABSOLUTE, here),
        ];
        assert_eq!(trip(pad, app, DOWN, 2), Some(want));
    }

    #[test]
    fn over_the_target_nothing_moves_and_a_far_place_is_refused() {
        let at = Point { x: 10, y: 20 };
        let kinds = |t: Vec<Fake>| t.into_iter().map(|e| e.0).collect::<Vec<_>>();
        let there = trip(at, at, DOWN, 1).map(kinds);
        assert_eq!(there, Some(vec![BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT]));
        let far = Point { x: 40_000, y: 0 };
        assert_eq!(trip(at, far, DOWN, 1), None);
    }
}
