//! Dead key then Space, used only where it types the character asked for under the stock Compose table, and the accented
//! letters and capitals typed with no keycode to borrow.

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

/// `map`'s board with `mix` acting, where no keycode may be borrowed, as on Wayland.
fn alone(map: &Keymap, mix: u8) -> Board<'_> {
    Board {
        spare: None,
        ..board(map, mix)
    }
}

#[test]
fn an_accented_letter_goes_as_its_dead_key_then_its_letter_where_none_may_be_borrowed() {
    let map = french();
    let small = [taps(&[], 34), taps(&[], 24)].concat();
    assert_eq!(typed(&alone(&map, 0), "â"), Ok(small));
    let capital = [taps(&[SHIFT_KEY], 34), taps(&[SHIFT_KEY], 24)].concat();
    assert_eq!(typed(&alone(&map, 0), "Ä"), Ok(capital));
    assert_eq!(typed(&board(&map, 0), "â"), Ok(borrowed(&['â'])));
    let no_letter = typed(&alone(&map, 0), "ê");
    assert_eq!(no_letter, Err(InjectError::Unmappable), "no e here");
    let no_dead_key = typed(&alone(&map, 0), "á");
    assert_eq!(no_dead_key, Err(InjectError::Unmappable));
}

#[test]
fn a_capital_only_caps_lock_gives_turns_it_on_for_its_press_alone() {
    let map = french();
    let caps = taps(&[], CAPS_KEY);
    let around = |key| [caps.clone(), taps(&[], key), caps.clone()].concat();
    assert_eq!(typed(&alone(&map, 0), "É"), Ok(around(11)));
    assert_eq!(typed(&board(&map, 0), "É"), Ok(borrowed(&['É'])));
    let none = Board {
        caps: None,
        ..alone(&map, 0)
    };
    assert_eq!(typed(&none, "É"), Err(InjectError::Unmappable));
}

#[test]
fn a_small_letter_caps_lock_would_lift_is_typed_with_it_off() {
    // A borrowed keycode is lifted too, so Caps Lock is turned off around the press even where one may be borrowed.
    let map = french();
    let caps = taps(&[], CAPS_KEY);
    let want = [caps.clone(), taps(&[], 11), caps].concat();
    assert_eq!(typed(&board(&map, LOCK), "é"), Ok(want.clone()));
    assert_eq!(typed(&alone(&map, LOCK), "é"), Ok(want));
}

#[test]
fn caps_lock_is_off_around_a_borrowed_letter_it_would_lift() {
    let map = arabic();
    let caps = taps(&[], CAPS_KEY);
    let lend = |c| [vec![Op::Bind(SPARE, c)], LENT_PRESS.to_vec()].concat();
    let want = [
        caps.clone(),
        lend('e'),
        caps,
        lend('E'),
        lend('1'),
        vec![Op::Unbind(SPARE)],
    ];
    assert_eq!(typed(&board(&map, LOCK), "eE1"), Ok(want.concat()));
    let plain = Ok(borrowed(&['e', 'E', '1']));
    assert_eq!(typed(&board(&map, 0), "eE1"), plain);
}
