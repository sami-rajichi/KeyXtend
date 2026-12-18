//! The keymap's lookups, and small keymaps built by hand that the layouts' and the typing's tests share.
#![allow(
    clippy::unnecessary_wraps,
    reason = "A key's level is an `Option`, so the keysym helpers give one."
)]

#[cfg(target_os = "linux")]
mod text;

use super::*;

/// How a key's level follows the modifiers, as xkeyboard-config's key types do.
#[derive(Copy, Clone)]
pub(crate) enum Kind {
    /// `ONE_LEVEL`: one level whatever is held.
    One,
    /// `TWO_LEVEL`: Shift gives level 2; Caps Lock does nothing.
    Two,
    /// `ALPHABETIC`: Shift or Caps Lock gives level 2, both give level 1.
    Alpha,
    /// `FOUR_LEVEL`: Shift adds one level, the third level two.
    Four,
}

/// The level `kind` reaches with modifier mix `mix`.
fn level(kind: Kind, mix: u8) -> u8 {
    let (shift, lock, l3) = (mix & SHIFT != 0, mix & LOCK != 0, mix & LEVEL3 != 0);
    match kind {
        Kind::One => 0,
        Kind::Two => u8::from(shift),
        Kind::Alpha => u8::from(shift ^ lock),
        Kind::Four => u8::from(shift) + 2 * u8::from(l3),
    }
}

/// A keysym of character `c`, numbered as xkbcommon numbers it: Latin-1 as itself, the rest from `0x0100_0000`.
pub(crate) fn sym(c: char) -> Option<Sym> {
    let n = u32::from(c);
    let code = if n < 0x100 { n } else { 0x0100_0000 + n };
    Some(Sym {
        code,
        ch: Some(c),
        dead: false,
    })
}

/// A dead keysym numbered `code` that shows `c`.
pub(crate) fn dead(code: u32, c: char) -> Option<Sym> {
    Some(Sym {
        code,
        ch: Some(c),
        dead: true,
    })
}

/// A keysym with no character, such as Shift's.
pub(crate) fn bare(code: u32) -> Option<Sym> {
    Some(Sym {
        code,
        ch: None,
        dead: false,
    })
}

/// One layout of a key: `levels` read as `kind` says.
pub(crate) fn group(kind: Kind, levels: &[Option<Sym>]) -> Group {
    let mut reach = [0; MIXES];
    for (mix, at) in (0u8..).zip(reach.iter_mut()) {
        *at = level(kind, mix);
    }
    Group {
        levels: levels.to_vec(),
        reach,
    }
}

/// A keymap of `keys`, each a keycode and its layouts.
pub(crate) fn keymap(keys: Vec<(u8, Vec<Group>)>) -> Keymap {
    let keys = keys
        .into_iter()
        .map(|(code, groups)| (code, Key { groups }))
        .collect();
    Keymap { keys, masks: MASKS }
}

/// `layout` with `variant` under xkeyboard-config's default rules and model, as the real-keymap tests compile it.
pub(crate) fn defaults(layout: &str, variant: &str) -> Rmlvo {
    let d = &TABLE.as_ref().unwrap().defaults;
    Rmlvo {
        rules: d.rules.clone(),
        model: d.model.clone(),
        layout: layout.into(),
        variant: variant.into(),
        options: String::new(),
    }
}

/// X11's masks of Shift, Mod5 (the third level) and Lock, as xkeyboard-config's keymaps map them.
pub(crate) const MASKS: [u16; 3] = [1, 1 << 7, 1 << 1];

#[test]
fn the_table_reads_with_the_dead_keys_windows_shows() {
    let table = TABLE.as_ref().unwrap();
    assert_eq!(table.dead(0xfe52), Some('^'));
    assert_eq!(table.dead(0xfe57), Some('¨'));
    assert_eq!(table.dead(0x0061), None);
    assert!(!table.mods.level3.is_empty());
    assert_eq!(table.keys.mix(table.keys.shift[0]), SHIFT);
    assert_eq!(table.keys.mix(table.keys.level3[0]), LEVEL3);
    assert_eq!(table.keys.mix(0x0061), 0);
}

#[test]
fn the_table_says_what_a_dead_key_then_space_types_under_compose() {
    let table = TABLE.as_ref().unwrap();
    assert_eq!(table.spaced(0xfe52), Some('^'));
    assert_eq!(table.spaced(0xfe51), Some('\''));
    assert_eq!(table.spaced(0xfe57), Some('"'));
    assert_eq!(table.spaced(0xfe58), Some('°'));
    assert_eq!(table.spaced(0x0061), None);
}

#[test]
fn the_table_takes_an_accented_letter_apart_into_its_dead_key_and_its_letter() {
    let table = TABLE.as_ref().unwrap();
    assert_eq!(table.accent('ê'), Some((0xfe52, 'e')));
    assert_eq!(table.accent('Ç'), Some((0xfe5b, 'C')));
    assert_eq!(table.accent('e'), None);
    let even = |d: &Dead| d.typed.chars().count() == d.letters.chars().count();
    assert!(
        table.dead.iter().all(even),
        "each accented letter has its own"
    );
}

#[test]
fn the_table_spells_each_lam_alef_form_as_its_two_letters_and_leaves_other_characters() {
    let table = TABLE.as_ref().unwrap();
    assert_eq!(table.spell('\u{FEFB}'), "لا");
    assert_eq!(table.spell('\u{FEF5}'), "لآ");
    assert_eq!(table.spell('\u{FEF7}'), "لأ");
    assert_eq!(table.spell('\u{FEF9}'), "لإ");
    assert_eq!(table.spell('ل'), "ل");
    assert!(table.spelled.values().all(|s| s.chars().count() == 2));
}

#[test]
fn a_key_reads_each_level_by_its_mix() {
    let map = keymap(vec![(24, vec![group(Kind::Alpha, &[sym('q'), sym('Q')])])]);
    assert_eq!(map.sym(24, 0, 0), sym('q'));
    assert_eq!(map.sym(24, 0, SHIFT), sym('Q'));
    assert_eq!(map.sym(24, 0, LOCK), sym('Q'));
    assert_eq!(map.sym(24, 0, LOCK | SHIFT), sym('q'));
    assert_eq!(map.sym(25, 0, 0), None, "no such key");
}

#[test]
fn what_caps_lock_lifts_joins_the_levels_once() {
    let (small, capital) = (sym('é').unwrap(), sym('É').unwrap());
    let mut key = group(Kind::Two, &[Some(small), sym('2')]);
    assert_eq!(key.lifted(1, sym('2').unwrap()), 1, "its own level");
    assert_eq!((key.lifted(0, capital), key.lifted(0, capital)), (2, 2));
    assert_eq!(key.levels, [Some(small), sym('2'), Some(capital)]);
    assert_eq!(key.lifted(u8::MAX, capital), u8::MAX, "no such level");
}

#[test]
fn a_layout_past_a_keys_own_wraps_into_them() {
    let one = group(Kind::One, &[sym('ض')]);
    let map = keymap(vec![(30, vec![one])]);
    for layout in 0..4 {
        assert_eq!(map.sym(30, layout, 0), sym('ض'), "layout {layout}");
    }
}

#[test]
fn a_level_with_no_keysym_gives_none() {
    let map = keymap(vec![(26, vec![group(Kind::Four, &[sym('e'), sym('E')])])]);
    assert_eq!(map.sym(26, 0, LEVEL3), None);
}

#[test]
fn the_base_key_of_a_keysym_is_the_first_in_keycode_order() {
    let shift = group(Kind::One, &[bare(0xffe1)]);
    let map = keymap(vec![(62, vec![shift.clone()]), (50, vec![shift])]);
    assert_eq!(map.base_key(0xffe1, 0), Some(50));
    assert_eq!(map.base_key(0xfe03, 0), None);
}

#[test]
fn a_shortcut_key_is_read_in_the_layout_in_use_else_in_the_others() {
    let c = |own: char| {
        vec![
            group(Kind::Two, &[sym('c'), sym('C')]),
            group(Kind::Two, &[sym(own)]),
        ]
    };
    let map = keymap(vec![
        (54, c('ؤ')),
        (
            55,
            vec![group(Kind::One, &[sym('x')]), group(Kind::One, &[sym('c')])],
        ),
    ]);
    assert_eq!(map.shortcut_key(0x63, 0), Some(54), "us: its own c");
    assert_eq!(
        map.shortcut_key(0x63, 1),
        Some(55),
        "the second layout's own c first"
    );
    assert_eq!(
        map.shortcut_key(0x78, 1),
        Some(55),
        "x from the first layout, as Arabic has none"
    );
    assert_eq!(map.shortcut_key(0x7a, 0), None);
}

#[test]
fn a_modifier_state_acts_as_the_mix_its_masks_name() {
    let map = keymap(Vec::new());
    let [shift, level3, caps] = MASKS.map(u32::from);
    assert_eq!(map.mix(0), 0);
    assert_eq!(map.mix(shift | caps), SHIFT | LOCK);
    assert_eq!(map.mix(level3 | 1 << 3), LEVEL3, "Mod1 adds nothing");
    let bare = Keymap {
        masks: [1, 0, 2],
        ..Keymap::default()
    };
    assert_eq!(
        bare.mix(u32::MAX),
        SHIFT | LOCK,
        "a keymap with no third level"
    );
}

#[test]
fn a_layout_types_like_another_when_its_character_keys_match() {
    let us = || vec![group(Kind::Alpha, &[sym('q'), sym('Q')])];
    let ar = || vec![group(Kind::Two, &[sym('ض'), sym('َ')])];
    let space = vec![group(Kind::One, &[sym(' ')])];
    let both = keymap(vec![(24, [us(), ar()].concat()), (65, space.clone())]);
    let alone = |g: Vec<Group>| keymap(vec![(24, g), (65, vec![group(Kind::One, &[sym('x')])])]);
    assert!(both.types_like(0, &alone(us()), 0));
    assert!(
        both.types_like(1, &alone(ar()), 0),
        "Space differs but shows nothing"
    );
    assert!(!both.types_like(1, &alone(us()), 0));
    assert!(
        !keymap(vec![(65, space)]).types_like(0, &alone(us()), 0),
        "no key to compare"
    );
}
