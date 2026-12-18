//! The press plans over small EN, FR and AR keymaps: held modifiers, Caps Lock, dead keys, the borrowed keycode, and a
//! layout change while keys are held.

mod dead;
#[cfg(target_os = "linux")]
mod real;
mod route;

use super::*;
use crate::keymap::tests::{Kind, bare, dead, group, keymap, sym};
use crate::keymap::{Group, LEVEL3, LOCK, SHIFT};
use kx_module_api::ports::{InjectError, TextRoute};
use proptest::prelude::*;

/// Shift, `AltGr`, Caps Lock and the spare keycode in these keymaps.
const SHIFT_KEY: u8 = 50;
const ALTGR_KEY: u8 = 108;
const CAPS_KEY: u8 = 66;
const SPARE: u8 = 200;
/// What follows binding the spare keycode: its press, then the wait.
const LENT_PRESS: [Op; 3] = [Op::Down(SPARE), Op::Up(SPARE), Op::Settle];

/// The keys every small keymap shares: Space, Enter, Shift and right Alt as `alt_r` (`Alt_R`, or the third level).
fn shared(alt_r: u32) -> Vec<(u8, Vec<Group>)> {
    vec![
        (65, vec![group(Kind::One, &[sym(' ')])]),
        (36, vec![group(Kind::One, &[sym('\r')])]),
        (SHIFT_KEY, vec![group(Kind::One, &[bare(0xffe1)])]),
        (ALTGR_KEY, vec![group(Kind::One, &[bare(alt_r)])]),
        (CAPS_KEY, vec![group(Kind::One, &[bare(0xffe5)])]),
    ]
}

/// US English: `a`, `1`, and right Alt as Alt.
fn english() -> Keymap {
    let mut keys = shared(0xffea);
    keys.push((38, vec![group(Kind::Alpha, &[sym('a'), sym('A')])]));
    keys.push((10, vec![group(Kind::Two, &[sym('1'), sym('!')])]));
    keymap(keys)
}

/// French AZERTY: `a`, `à 0 @`, `é 2` with a dead `~` on `AltGr` and `É` under Caps Lock, and the dead `^ ¨` key.
fn french() -> Keymap {
    let mut keys = shared(0xfe03);
    keys.push((24, vec![group(Kind::Alpha, &[sym('a'), sym('A')])]));
    keys.push((19, vec![group(Kind::Four, &[sym('à'), sym('0'), sym('@')])]));
    let e = [sym('é'), sym('2'), dead(0xfe53, '~'), None, sym('É')];
    let mut e = group(Kind::Four, &e);
    e.reach[usize::from(LOCK)] = 4;
    keys.push((11, vec![e]));
    keys.push((
        34,
        vec![group(Kind::Four, &[dead(0xfe52, '^'), dead(0xfe57, '¨')])],
    ));
    keymap(keys)
}

/// Arabic: `ش` with kasra on Shift.
fn arabic() -> Keymap {
    let mut keys = shared(0xfe03);
    keys.push((38, vec![group(Kind::Two, &[sym('ش'), sym('\u{650}')])]));
    keymap(keys)
}

/// A board over `map` in group 0 with `mix` acting, its Shift and `AltGr` keys, and the spare keycode.
fn board(map: &Keymap, mix: u8) -> Board<'_> {
    let level3 = map.sym(ALTGR_KEY, 0, 0).is_some_and(|s| s.code == 0xfe03);
    Board {
        map,
        group: 0,
        mix,
        shift: Some(SHIFT_KEY),
        level3: level3.then_some(ALTGR_KEY),
        caps: Some(CAPS_KEY),
        spare: Some(SPARE),
    }
}

fn typed(b: &Board<'_>, s: &str) -> Result<Vec<Op>, InjectError> {
    text(b, s, TextRoute::Unicode)
}

/// The plan that borrows the spare keycode for each of `chars`, then gives it back.
fn borrowed(chars: &[char]) -> Vec<Op> {
    let lend = |&c: &char| std::iter::once(Op::Bind(SPARE, c)).chain(LENT_PRESS);
    let each = chars.iter().flat_map(lend);
    each.chain([Op::Unbind(SPARE)]).collect()
}

#[test]
fn the_table_reads_with_a_wait_for_the_borrowed_keycode() {
    let t = TABLE.as_ref().unwrap();
    assert!(t.borrow.settle_ms > 0);
    assert!(!t.proc.root.is_empty() && !t.proc.exe.is_empty());
}

#[test]
fn a_chord_presses_its_keys_in_order_and_lets_go_in_reverse() {
    let want = [
        Op::Down(37),
        Op::Down(50),
        Op::Down(28),
        Op::Up(28),
        Op::Up(50),
        Op::Up(37),
    ];
    assert_eq!(taps(&[37, 50], 28), want);
    assert_eq!(taps(&[], 9), [Op::Down(9), Op::Up(9)]);
}

#[test]
fn a_letter_goes_as_its_key_with_the_shift_its_level_needs() {
    let map = english();
    assert_eq!(typed(&board(&map, 0), "a"), Ok(taps(&[], 38)));
    assert_eq!(typed(&board(&map, 0), "A"), Ok(taps(&[SHIFT_KEY], 38)));
    assert_eq!(typed(&board(&map, 0), "!"), Ok(taps(&[SHIFT_KEY], 10)));
}

#[test]
fn caps_lock_on_turns_a_letters_shift_around_and_leaves_digits() {
    let map = english();
    assert_eq!(typed(&board(&map, LOCK), "a"), Ok(taps(&[SHIFT_KEY], 38)));
    assert_eq!(typed(&board(&map, LOCK), "A"), Ok(taps(&[], 38)));
    assert_eq!(typed(&board(&map, LOCK), "1"), Ok(taps(&[], 10)));
}

#[test]
fn a_held_shift_is_not_pressed_again_and_a_level_it_blocks_is_borrowed() {
    let map = english();
    assert_eq!(typed(&board(&map, SHIFT), "A"), Ok(taps(&[], 38)));
    // The lent keycode holds `a` on both levels, so the held Shift leaves it small.
    assert_eq!(typed(&board(&map, SHIFT), "a"), Ok(borrowed(&['a'])));
}

#[test]
fn altgr_types_the_third_level_on_azerty_and_a_held_altgr_is_left_held() {
    let map = french();
    assert_eq!(typed(&board(&map, 0), "@"), Ok(taps(&[ALTGR_KEY], 19)));
    assert_eq!(typed(&board(&map, LEVEL3), "@"), Ok(taps(&[], 19)));
    assert_eq!(typed(&board(&map, 0), "0"), Ok(taps(&[SHIFT_KEY], 19)));
}

#[test]
fn a_character_only_on_a_dead_key_goes_as_the_dead_key_then_space() {
    let map = french();
    let space = taps(&[], 65);
    let hat = [taps(&[], 34), space.clone()].concat();
    assert_eq!(typed(&board(&map, 0), "^"), Ok(hat));
    let tilde = [taps(&[ALTGR_KEY], 11), space].concat();
    assert_eq!(typed(&board(&map, 0), "~"), Ok(tilde));
}

#[test]
fn a_character_outside_the_en_fr_and_ar_keymaps_borrows_one_keycode_and_gives_it_back() {
    for (map, c) in [
        (english(), 'ش'),
        (french(), 'ض'),
        (arabic(), 'é'),
        (arabic(), '😀'),
    ] {
        assert_eq!(
            typed(&board(&map, 0), &c.to_string()),
            Ok(borrowed(&[c])),
            "{c}"
        );
    }
}

#[test]
fn arabic_types_its_own_letters_and_harakat_by_their_keys() {
    let map = arabic();
    let want = [taps(&[], 38), taps(&[SHIFT_KEY], 38)].concat();
    assert_eq!(typed(&board(&map, 0), "ش\u{650}"), Ok(want));
}

#[test]
fn borrowed_characters_share_the_keycode_and_give_it_back_once_at_the_end() {
    let map = english();
    let lend = |c| {
        [
            Op::Bind(SPARE, c),
            Op::Down(SPARE),
            Op::Up(SPARE),
            Op::Settle,
        ]
    };
    let want = [
        lend('ش').to_vec(),
        taps(&[], 38),
        lend('ك').to_vec(),
        vec![Op::Unbind(SPARE)],
    ];
    assert_eq!(typed(&board(&map, 0), "شaك"), Ok(want.concat()));
}

#[test]
fn the_keys_route_and_a_keymap_with_no_spare_keycode_borrow_nothing() {
    let map = english();
    assert_eq!(
        text(&board(&map, 0), "aش", TextRoute::Keys),
        Err(InjectError::Unmappable)
    );
    let full = Board {
        spare: None,
        ..board(&map, 0)
    };
    assert_eq!(typed(&full, "ش"), Err(InjectError::Unmappable));
    assert_eq!(
        text(&board(&map, 0), "a", TextRoute::Keys),
        Ok(taps(&[], 38))
    );
}

#[test]
fn a_line_break_goes_as_one_enter() {
    let map = english();
    let enter = taps(&[], 36);
    let want = [
        taps(&[], 38),
        enter.clone(),
        taps(&[], 38),
        enter,
        taps(&[], 38),
    ]
    .concat();
    assert_eq!(typed(&board(&map, 0), "a\na\r\na"), Ok(want));
}

#[test]
fn a_borrowed_character_plans_the_same_whatever_the_layout_in_use() {
    // Edge case 9: the borrowed keycode holds one level in one group, which XKB wraps into every group.
    let map = keymap(vec![(
        38,
        vec![
            group(Kind::Alpha, &[sym('a'), sym('A')]),
            group(Kind::Two, &[sym('ش'), sym('\u{650}')]),
        ],
    )]);
    let plans: Vec<_> = (0..4)
        .map(|g| {
            typed(
                &Board {
                    group: g,
                    ..board(&map, 0)
                },
                "€",
            )
        })
        .collect();
    assert!(
        plans.iter().all(|p| *p == Ok(borrowed(&['€']))),
        "{plans:?}"
    );
    let in_arabic = typed(
        &Board {
            group: 1,
            ..board(&map, 0)
        },
        "ش",
    );
    assert_eq!(in_arabic, Ok(taps(&[], 38)), "a key of the layout in use");
}

#[test]
fn undo_lets_go_of_held_keys_newest_first_and_gives_back_a_bound_keycode() {
    let cut = [Op::Down(SHIFT_KEY), Op::Down(38)];
    assert_eq!(undo(&cut), [Op::Up(38), Op::Up(SHIFT_KEY)]);
    let lent = [Op::Bind(SPARE, 'ش'), Op::Down(SPARE)];
    assert_eq!(undo(&lent), [Op::Up(SPARE), Op::Unbind(SPARE)]);
    assert_eq!(undo(&borrowed(&['ش'])), []);
}

#[test]
fn the_spare_keycode_is_the_highest_with_no_keysym() {
    let syms = [0x61, 0x41, 0, 0, 0x62, 0, 0, 0];
    assert_eq!(spare(8, 2, &syms), Some(11));
    assert_eq!(spare(8, 2, &[0x61, 0x41]), None);
    assert_eq!(
        spare(8, 0, &[0, 0x61]),
        Some(8),
        "a mapping of no keysyms counts one a key"
    );
}

proptest! {
    #[test]
    fn every_key_goes_up_by_its_keycode_and_every_cut_is_undone(
        s in proptest::collection::vec(prop::sample::select(vec!['a', 'A', '@', '0', '^', '~', 'ش', '\n', '€']), 0..12),
        cut in 0usize..64,
    ) {
        let map = french();
        let text: String = s.into_iter().collect();
        let plan = typed(&board(&map, 0), &text).unwrap();
        prop_assert!(undo(&plan).is_empty(), "a whole plan leaves nothing down or bound");
        let sent = &plan[..cut.min(plan.len())];
        let mut whole = sent.to_vec();
        whole.extend(undo(sent));
        prop_assert!(undo(&whole).is_empty());
        let mut d: Vec<u8> = plan.iter().filter_map(|o| if let Op::Down(k) = o { Some(*k) } else { None }).collect();
        let mut u: Vec<u8> = plan.iter().filter_map(|o| if let Op::Up(k) = o { Some(*k) } else { None }).collect();
        d.sort_unstable();
        u.sort_unstable();
        prop_assert_eq!(d, u);
    }
}
