//! The Wayland route's pure parts: the table, the token's rules, a plan's keys on an EIS wire fake, and the keyboard
//! device's state; `keyboard` and `pointer` drive each device over the same fake.

mod keyboard;
mod lights;
#[cfg(target_os = "linux")]
mod linux;
mod pointer;

use super::device::{Held, Keys, Wheel, Wire, emit, keymap_len, keymap_text, keys};
use super::token::{parse, private};
use super::{TABLE, Table};
use crate::inject::{Op, taps};
use crate::keycodes::{KEYCODES, Keycodes};
use crate::keymap::tests::{Kind, MASKS, group, keymap, sym};
use crate::keymap::{LEVEL3, LOCK, Now, SHIFT};
use std::sync::{Arc, Mutex};

/// A user id.
const ME: u32 = 1000;
/// A token as the portal writes one.
const UUID: &str = "3f2a9c1e-8b7d-4e6f-a5c4-1d2e3f4a5b6c";

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

fn codes() -> &'static Keycodes {
    KEYCODES.as_ref().unwrap()
}

/// An EIS wire that notes what it is given in a log its clones share, and takes it or not.
#[derive(Clone, Default)]
struct FakeWire {
    log: Arc<Mutex<Vec<String>>>,
    refuse: bool,
}

impl FakeWire {
    /// Notes `what` the wire was given.
    fn note(&self, what: impl Into<String>) {
        self.log.lock().unwrap().push(what.into());
    }

    /// What the wire was given so far.
    fn noted(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}

impl Wire for FakeWire {
    type Id = u32;

    fn start(&mut self) {
        self.note("start");
    }

    fn stop(&mut self) {
        self.note("stop");
    }

    fn flush(&mut self) -> bool {
        self.note("flush");
        !self.refuse
    }

    fn close(&mut self) {
        self.note("close");
    }
}

impl Keys for FakeWire {
    fn key(&mut self, code: u32, down: bool) {
        let way = if down { "down" } else { "up" };
        self.note(format!("{way} {code}"));
    }
}

impl Wheel for FakeWire {
    fn go(&mut self, [x, y]: [f64; 2]) {
        self.note(format!("go {x} {y}"));
    }

    fn nudge(&mut self, [x, y]: [f64; 2]) {
        self.note(format!("nudge {x} {y}"));
    }

    fn notch(&mut self, [x, y]: [i32; 2]) {
        self.note(format!("notch {x} {y}"));
    }
}

#[test]
fn the_table_reads_with_version_two_and_an_owner_only_token() {
    let t = table();
    assert_eq!(t.portal.version, 2);
    assert_eq!(t.token.mode & 0o077, 0, "owner-only");
    assert!(t.portal.wait_ms > 0 && t.eis.wait_ms > 0 && t.eis.max_keymap > 0);
    assert!((1..t.portal.wait_ms).contains(&t.portal.back_ms));
    assert!(!t.eis.name.is_empty() && !t.token.file.is_empty());
}

#[test]
fn a_uuid_reads_as_a_token_and_anything_else_does_not() {
    let t = &table().token;
    let read = parse(&format!("{UUID}\n"), t).map(|w| w.expose().clone());
    assert_eq!(read.as_deref(), Some(UUID));
    let long = "a".repeat(t.max_bytes + 1);
    for bad in ["", "  ", "a b", "../x", "ü", "token\0", long.as_str()] {
        assert!(parse(bad, t).is_none(), "{bad:?}");
    }
}

#[test]
fn a_token_never_prints() {
    let token = parse(UUID, &table().token).unwrap();
    assert!(!format!("{token:?}").contains("3f2a"));
}

#[test]
fn only_a_file_of_ours_with_no_group_or_other_bits_is_private() {
    assert!(private(true, 0o100_600, ME, ME));
    assert!(private(true, 0o400, ME, ME), "fewer bits");
    for mode in [0o640, 0o604, 0o660, 0o666, 0o610] {
        assert!(!private(true, mode, ME, ME), "{mode:o}");
    }
    assert!(!private(true, 0o600, ME + 1, ME), "another owner");
    assert!(!private(false, 0o600, ME, ME), "a folder or a link");
}

#[test]
fn a_plan_goes_as_evdev_codes_in_one_sequence_each_key_in_its_frame() {
    // Left Shift (X11 50, KEY_LEFTSHIFT 42) held over A (X11 38, KEY_A 30).
    let keys = keys(&taps(&[50], 38), codes()).unwrap();
    assert_eq!(keys, [(42, true), (30, true), (30, false), (42, false)]);
    let mut wire = FakeWire::default();
    assert!(emit(&keys, &mut wire));
    let want = [
        "start", "down 42", "down 30", "up 30", "up 42", "stop", "flush",
    ];
    assert_eq!(wire.noted(), want);
}

#[test]
fn a_plan_that_binds_a_keycode_sends_nothing_on_wayland() {
    for op in [Op::Bind(200, 'ش'), Op::Settle, Op::Unbind(200)] {
        assert_eq!(keys(&[Op::Down(38), op, Op::Up(38)], codes()), None);
    }
    assert_eq!(
        keys(&[Op::Down(3)], codes()),
        None,
        "below the evdev offset"
    );
}

#[test]
fn a_wire_the_compositor_does_not_drain_in_time_says_so() {
    let mut wire = FakeWire {
        refuse: true,
        ..FakeWire::default()
    };
    assert!(!emit(&[(30, true), (30, false)], &mut wire));
    assert_eq!(wire.noted().last().map(String::as_str), Some("flush"));
}

#[test]
fn a_device_starts_paused_with_nothing_said_and_follows_the_modifiers() {
    let a = group(Kind::Alpha, &[sym('a'), sym('A')]);
    let mut held = Held::new(Arc::new(keymap(vec![(38, vec![a])])));
    assert!(!held.resumed);
    assert_eq!(held.said, None);
    let [shift, level3, caps] = MASKS.map(u32::from);
    held.modifiers(shift, 0, caps, 1);
    assert_eq!(
        held.said,
        Some(Now {
            group: 1,
            mix: SHIFT | LOCK
        })
    );
    held.modifiers(0, level3, 0, 0);
    assert_eq!(
        held.said,
        Some(Now {
            group: 0,
            mix: LEVEL3
        }),
        "a latched AltGr"
    );
}

#[test]
fn a_keymap_is_read_within_its_size_up_to_its_nul() {
    assert_eq!(keymap_len(0, 10), None, "empty");
    assert_eq!(keymap_len(10, 10), Some(10));
    assert_eq!(keymap_len(11, 10), None, "past the table's size");
    let text = keymap_text(b"xkb_keymap {};\0\0".to_vec());
    assert_eq!(text.as_deref(), Some("xkb_keymap {};"));
    assert_eq!(keymap_text(vec![0xff, 0xfe]), None, "not UTF-8");
}
