//! Which devices the hook grabs and what their copies offer.

use super::super::caps::{
    AXIS, Axis, Caps, abs_setup, codes, copy_name, ours, setup_bytes, sys_codes,
};
use super::table;

/// The kernel's numbers these tests write abilities with.
const BTN_LEFT: u16 = 0x110;
const BTN_RIGHT: u16 = 0x111;
const BTN_TOOL_FINGER: u16 = 0x145;
const KEY_ESC: u16 = 1;

fn axis(min: i32, max: i32) -> Axis {
    Axis {
        min,
        max,
        ..Axis::default()
    }
}

/// A mouse that moves, a tablet that places, and a touchpad.
fn mouse() -> Caps {
    Caps {
        keys: vec![BTN_LEFT, BTN_RIGHT],
        rels: vec![0, 1, 8],
        ..Caps::default()
    }
}

fn tablet() -> Caps {
    Caps {
        keys: vec![BTN_LEFT],
        rels: vec![8],
        abs: vec![(0, axis(0, 32767)), (1, axis(0, 32767))],
        ..Caps::default()
    }
}

#[test]
fn a_bit_set_names_its_codes_lowest_first() {
    assert_eq!(codes(&[0b0000_0011, 0, 0b1000_0000]), [0, 1, 23]);
    assert!(codes(&[0, 0]).is_empty());
}

#[test]
fn mice_and_tablets_point_but_not_touchpads_keyboards_or_half_axes() {
    let t = table();
    assert!(mouse().points(t) && tablet().points(t));
    let mut pad = tablet();
    pad.keys.push(BTN_TOOL_FINGER);
    assert!(!pad.points(t), "a touchpad's taps are the desktop's own");
    let keyboard = Caps {
        keys: vec![KEY_ESC],
        ..Caps::default()
    };
    assert!(!keyboard.points(t));
    let half = Caps {
        rels: vec![0],
        ..mouse()
    };
    assert!(!half.points(t));
}

#[test]
fn only_a_tablet_has_ranges() {
    let t = table();
    assert_eq!(mouse().ranges(t), None);
    assert_eq!(tablet().ranges(t), Some(((0, 32767), (0, 32767))));
}

#[test]
fn a_copy_offers_its_devices_keys_and_the_engines_once_each() {
    let t = table();
    let keys = mouse().copy_keys(t);
    assert!(keys.contains(&BTN_LEFT) && keys.contains(&KEY_ESC));
    let one = tablet().copy_keys(t);
    let b = &t.buttons;
    let all = [b.left, b.right, b.middle].iter().all(|k| one.contains(k));
    assert!(all, "a switch with one button still gives a right-click");
    let mut sorted = keys.clone();
    sorted.dedup();
    assert_eq!(keys, sorted);
}

#[test]
fn a_copys_name_carries_the_mark_and_fits_with_its_end() {
    let mark = " (KeyXtend)";
    let name = copy_name("Logitech Mouse", mark, 80);
    assert_eq!(name, b"Logitech Mouse (KeyXtend)");
    assert!(ours("Logitech Mouse (KeyXtend)", mark) && !ours("Logitech Mouse", mark));
    let long = "é".repeat(60);
    let cut = copy_name(&long, mark, 80);
    assert!(cut.len() < 80 && cut.ends_with(mark.as_bytes()));
    assert!(
        std::str::from_utf8(&cut).is_ok(),
        "cut at a whole character"
    );
}

#[test]
fn the_setup_bytes_follow_the_kernels_layout() {
    let id = [3, 0x80ee, 0x21, 0x110];
    let b = setup_bytes(id, b"Mouse", 80);
    assert_eq!(b.len(), 8 + 80 + 4);
    assert_eq!(&b[..2], &3u16.to_ne_bytes());
    assert_eq!(&b[8..13], b"Mouse");
    assert!(b[13..88].iter().all(|&c| c == 0));
    let a = axis(-5, 99);
    assert_eq!(Axis::read(&a.bytes()), a);
    let s = abs_setup(1, a);
    assert_eq!((s.len(), &s[..2]), (4 + AXIS, &1u16.to_ne_bytes()[..]));
}

#[test]
fn the_systems_hex_words_name_their_codes_with_the_highest_word_first() {
    let left_to_middle = [BTN_LEFT, BTN_RIGHT, 0x112, 0x113, 0x114];
    assert_eq!(sys_codes("1f0000 0 0 0 0\n", 64).unwrap(), left_to_middle);
    assert_eq!(sys_codes("3", 64).unwrap(), [0, 1]);
    assert_eq!(sys_codes("1 0", 32).unwrap(), [32]);
    assert!(sys_codes("0\n", 64).unwrap().is_empty());
    assert_eq!(sys_codes("1z 0", 64), None, "a word that is not hex");
}

#[test]
fn the_systems_lists_tell_a_mouse_from_a_touchpad_and_a_keyboard() {
    let t = table();
    let mouse = Caps::sys("1f0000 0 0 0 0", "1943", "0", 64).unwrap();
    assert!(mouse.points(t));
    let pad = Caps::sys("6420 30000 0 0 0 0", "0", "660800011000003", 64).unwrap();
    assert!(!pad.points(t), "a touchpad has the finger tool");
    let keyboard = Caps::sys("fffffffffffffffe", "0", "0", 64).unwrap();
    assert!(!keyboard.points(t));
    assert_eq!(Caps::sys("1", "x", "0", 64), None);
}
