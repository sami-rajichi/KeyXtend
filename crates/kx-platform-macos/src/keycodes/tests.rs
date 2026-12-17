//! The shipped key code table: whole, with no code twice, and the modifier keys' flags.

use super::*;
use std::collections::BTreeSet;

/// Every bit a modifier key sets in an event's flags.
fn bits(t: &Keycodes) -> u64 {
    t.modifiers.iter().fold(0, |all, m| all | m.flags())
}

fn table() -> &'static Keycodes {
    KEYCODES.as_ref().unwrap()
}

#[test]
fn every_key_has_one_code_of_its_own_on_either_keyboard() {
    let t = table();
    for iso in [false, true] {
        let codes = t.codes(iso);
        let own: BTreeSet<Code> = codes.iter().copied().collect();
        assert_eq!(own.len(), t.keys.len(), "iso: {iso}");
    }
}

#[test]
fn letters_and_named_keys_go_to_their_places() {
    let t = table();
    let want = [
        (0x1E, 0x00),
        (0x2C, 0x06),
        (0x1C, 0x24),
        (0xE053, 0x75),
        (0xE05B, 0x37),
    ];
    for (scan, code) in want {
        assert_eq!(t.code(Scan::new(scan), false), Some(code), "{scan:#x}");
    }
    assert_eq!(t.code(Scan::new(0xE11D), false), None, "Pause's odd code");
}

#[test]
fn an_iso_keyboard_swaps_the_two_keys_macos_swaps() {
    let t = table();
    let (left_of_one, by_shift) = (Scan::new(0x29), Scan::new(0x56));
    let pair = |iso| (t.code(left_of_one, iso), t.code(by_shift, iso));
    let (grave, section) = (Some(0x32), Some(0x0A));
    assert_eq!(pair(false), (grave, section));
    assert_eq!(pair(true), (section, grave));
}

#[test]
fn each_kind_has_a_left_and_a_right_key_told_apart_by_their_side_bits() {
    let t = table();
    for kind in Kind::ALL {
        let of_kind: Vec<Modifier> = t
            .modifiers
            .iter()
            .copied()
            .filter(|m| m.kind == kind)
            .collect();
        assert_eq!(of_kind.len(), 2, "{kind:?}");
        assert_ne!(of_kind[0].flags(), of_kind[1].flags(), "{kind:?}");
        assert!(of_kind.iter().all(|m| m.flags() & kind.flag() != 0));
        assert_eq!(t.key_of(kind), Some(of_kind[0].key), "the left one");
        assert_eq!(t.modifier(of_kind[1].key), Some(of_kind[1]));
    }
    assert_eq!(t.modifier(0x00), None, "A is no modifier");
    assert_eq!(bits(t).count_ones(), 12, "four masks and eight sides");
}

#[test]
fn only_named_and_keypad_keys_carry_a_mark_and_no_mark_is_a_modifier_s() {
    let t = table();
    let (arrow, f1, seven, letter) = (0x7B, 0x7A, 0x59, 0x08);
    assert_eq!(t.marks(arrow), t.marks(f1) | t.marks(seven));
    assert!(t.marks(f1) != 0 && t.marks(seven) != 0 && t.marks(letter) == 0);
    let all = t.marks.iter().fold(0, |all, m| all | m.mask);
    assert_eq!(all & bits(t), 0);
    assert_eq!(t.said(), all | bits(t));
    let known = t.codes(false);
    let mut named = t.marks.iter().flat_map(|m| &m.keys);
    assert!(named.all(|k| known.contains(k)), "a key the board has");
}

#[test]
fn a_table_with_a_key_twice_or_a_swap_of_no_key_is_refused() {
    let with = |keys: &str, iso: &str| {
        format!("keys = [{keys}]\niso = [{iso}]\nmarks = []\nmodifiers = []\n")
    };
    assert!(Keycodes::parse(&with("[1, 2], [3, 4]", "[1, 4]")).is_some());
    assert!(Keycodes::parse(&with("[1, 2], [1, 4]", "")).is_none());
    assert!(Keycodes::parse(&with("[1, 2]", "[9, 4]")).is_none());
    assert!(Keycodes::parse("not toml =").is_none());
}
