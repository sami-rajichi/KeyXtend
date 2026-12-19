//! The host's gap after a press it makes: what waits, what goes, and what a press hears meanwhile.

use super::{BTN_LEFT, BTN_RIGHT, Fake, KEY, MOUSE, REL, SYN, Script, host, p, raw, sent, table};
use crate::pointer::host::Look;
use kx_module_api::Mono;
use kx_module_api::ports::{Button, PointerAct, PointerEvent};
use std::sync::Arc;

/// The gap after a press the hook makes, in µs.
fn gap_us() -> u64 {
    table().hook.press_gap_ms * 1_000
}

#[test]
fn a_dropped_press_sends_only_the_engines_acts_and_what_passed_after_waits_the_gap() {
    let mut script = Script::default();
    script.acts = vec![PointerAct::Down(Button::Right, p(100, 100))];
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(KEY, BTN_LEFT, 1), raw(REL, 0, 1)]);
    let press = vec![raw(KEY, BTN_RIGHT, 1), raw(SYN, 0, 0)];
    assert_eq!(sent(&h), vec![press.clone()]);
    assert_eq!(h.deadline(), Some(Mono::from_us(gap_us())));
    h.desk.at.set(gap_us() - 1);
    h.turn(false);
    assert_eq!(
        sent(&h).len(),
        1,
        "a move inside the gap would place the press there"
    );
    h.desk.at.set(gap_us());
    h.turn(false);
    let want = vec![press, vec![raw(REL, 0, 1), raw(SYN, 0, 0)]];
    assert_eq!(sent(&h), want);
    assert_eq!(h.deadline(), None);
    assert!(
        h.desk
            .sent
            .lock()
            .unwrap()
            .iter()
            .all(|(dev, _)| *dev == MOUSE.id)
    );
}

#[test]
fn the_stop_sends_what_waits_in_the_gap_and_then_its_let_go() {
    let mut script = Script::default();
    script.acts = vec![PointerAct::Down(Button::Left, p(100, 100))];
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(KEY, BTN_LEFT, 1)]);
    h.frame(MOUSE, &[raw(REL, 0, 1)]);
    h.stop();
    let want = vec![
        vec![raw(KEY, BTN_LEFT, 1), raw(SYN, 0, 0)],
        vec![raw(REL, 0, 1), raw(SYN, 0, 0)],
        vec![raw(KEY, 1, 0), raw(SYN, 0, 0)],
    ];
    assert_eq!(sent(&h), want);
}

#[test]
fn a_press_inside_the_gap_keeps_the_hands_place_as_the_x_server_has_not_seen_the_moves_owed() {
    let fake = Fake {
        look: Look {
            ours: false,
            dpi: 96,
            at: Some(p(5, 6)),
        },
        ..Fake::default()
    };
    let mut script = Script::default();
    script.acts = vec![PointerAct::Down(Button::Right, p(5, 6))];
    let heard = Arc::clone(&script.heard);
    let mut h = host(fake, script);
    h.frame(MOUSE, &[raw(KEY, BTN_LEFT, 1)]);
    h.frame(MOUSE, &[raw(REL, 0, 2)]);
    h.frame(MOUSE, &[raw(KEY, BTN_RIGHT, 1)]);
    let right = heard.lock().unwrap()[2];
    let want = PointerEvent::Down {
        button: Button::Right,
        at: p(7, 6),
        ours: false,
        dpi: 96,
    };
    assert_eq!(
        right, want,
        "the move still waits, so the server's place is old"
    );
}

#[test]
fn each_press_the_engine_makes_starts_its_own_gap() {
    let mut script = Script::default();
    let (down, up) = (
        PointerAct::Down(Button::Left, p(100, 100)),
        PointerAct::Up(Button::Left, p(100, 100)),
    );
    script.acts = vec![down, up, down, up];
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(KEY, BTN_LEFT, 1)]);
    let (press, lift) = (raw(KEY, BTN_LEFT, 1), raw(KEY, BTN_LEFT, 0));
    h.desk.at.set(gap_us());
    h.turn(false);
    let twice = vec![lift, raw(SYN, 0, 0), press, raw(SYN, 0, 0)];
    assert_eq!(sent(&h), vec![vec![press, raw(SYN, 0, 0)], twice]);
    assert_eq!(h.deadline(), Some(Mono::from_us(2 * gap_us())));
    h.desk.at.set(2 * gap_us());
    h.turn(false);
    assert_eq!(
        sent(&h).len(),
        3,
        "the last let-go waits the second press's gap"
    );
}
