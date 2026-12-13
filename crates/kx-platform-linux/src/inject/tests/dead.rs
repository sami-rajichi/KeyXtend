//! Dead key then Space, used only where it types the character asked for under the stock Compose table.

use super::*;

#[test]
fn a_dead_key_then_space_types_what_compose_gives_it() {
    let map = french();
    let quote = [taps(&[SHIFT_KEY], 34), taps(&[], 65)].concat();
    assert_eq!(typed(&board(&map, 0), "\""), Ok(quote));
}

#[test]
fn a_dead_keys_own_mark_that_compose_does_not_give_is_borrowed_or_unmappable() {
    let map = french();
    assert_eq!(typed(&board(&map, 0), "¨"), Ok(borrowed(&['¨'])));
    let keys = text(&board(&map, 0), "¨", TextRoute::Keys);
    assert_eq!(keys, Err(InjectError::Unmappable));
}
