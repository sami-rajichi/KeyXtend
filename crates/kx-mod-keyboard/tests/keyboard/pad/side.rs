//! The pad with the side block off (review M3): the pad and its Stop leave with the block, so a scroll stops, whether
//! the block went while the pad scrolled or the keyboard started without it.

use super::{Heard, Pad};
use crate::minimal::off;
use kx_module_api::ports::Dir;

#[test]
fn switching_the_side_block_off_while_the_pad_scrolls_stops_it() {
    let mut p = Pad::quiet(None);
    p.scroll(true, Some(Dir::Down), false);
    assert!(p.heard().is_empty(), "the block shows, so it scrolls on");
    p.b.rig.restart(Some(off()));
    assert_eq!(p.heard(), [Heard::Stop, Heard::Ask]);
}

#[test]
fn a_keyboard_without_the_side_block_stops_a_scroll_it_hears() {
    let p = Pad::quiet(Some(off()));
    p.scroll(true, None, false);
    assert!(p.heard().is_empty(), "still, so nothing to stop");
    p.scroll(true, Some(Dir::Up), true);
    assert_eq!(p.heard(), [Heard::Stop]);
}
