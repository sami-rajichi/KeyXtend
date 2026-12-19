//! Two devices for one hand, as a head pointer beside a switch or a virtual machine's mouse: one moves, the other
//! presses, and whatever goes down on a copy comes up on that copy.

use super::{BTN_LEFT, BTN_RIGHT, Dev, Fake, KEY, MOUSE, REL, SYN, Script, host, p, raw, table};
use crate::pointer::frame::Raw;
use crate::pointer::host::Host;
use kx_module_api::Mono;
use kx_module_api::ports::{Button, PointerAct, Scan};

/// The device with the button, beside `MOUSE`, which moves.
const SWITCH: Dev = Dev { id: 8, scale: None };
/// Ctrl, as the kernel and as the engine name it.
const CTRL: u16 = 29;
const CTRL_SCAN: Scan = Scan::new(0x1d);
const WHEEL: u16 = 8;

/// Every write as it went, once the gaps have ended.
fn all(h: &mut Host<Fake>) -> Vec<(u64, Vec<Raw>)> {
    while let Some(due) = h.deadline() {
        h.desk.at.set(due.as_us());
        h.turn(false);
    }
    h.desk.sent.lock().unwrap().clone()
}

/// What each copy holds down after `writes`, as the kernel follows it: a copy ignores the release of what it lacks.
fn left_down(writes: &[(u64, Vec<Raw>)]) -> Vec<(u64, u16)> {
    let mut down = Vec::new();
    for (dev, raws) in writes {
        for r in raws.iter().filter(|r| r.kind == KEY) {
            down.retain(|d| *d != (*dev, r.code));
            if r.value == 1 {
                down.push((*dev, r.code));
            }
        }
    }
    down
}

/// An engine that keeps a left press back and sends `acts` at the next move.
fn at_move(acts: &[PointerAct]) -> Script {
    let mut script = Script::default();
    script.moving = acts.to_vec();
    script
}

#[test]
fn a_drag_pressed_on_one_device_and_moved_by_another_ends_where_it_began() {
    let down = PointerAct::Down(Button::Left, p(100, 100));
    let mut h = host(Fake::default(), at_move(&[down]));
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 1)]);
    h.frame(MOUSE, &[raw(REL, 0, 9)]);
    h.frame(MOUSE, &[raw(REL, 0, 4)]);
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 0)]);
    let writes = all(&mut h);
    assert_eq!(left_down(&writes), vec![], "nothing stays pressed");
    let last = (MOUSE.id, vec![raw(KEY, BTN_LEFT, 0), raw(SYN, 0, 0)]);
    assert_eq!(writes.last(), Some(&last), "let go behind the drag's moves");
}

#[test]
fn the_engines_own_let_go_reaches_the_copy_that_holds_its_press_and_its_modifier() {
    let mut script = at_move(&[
        PointerAct::KeyDown(CTRL_SCAN),
        PointerAct::Down(Button::Left, p(100, 100)),
    ]);
    script.lifts = vec![
        PointerAct::Up(Button::Left, p(100, 100)),
        PointerAct::KeyUp(CTRL_SCAN),
    ];
    let mut h = host(Fake::default(), script);
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 1)]);
    h.frame(MOUSE, &[raw(REL, 0, 9)]);
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 0)]);
    let writes = all(&mut h);
    let pressed = |code| writes.iter().any(|(_, w)| w.contains(&raw(KEY, code, 1)));
    assert!(pressed(CTRL) && pressed(BTN_LEFT), "both went down first");
    assert_eq!(left_down(&writes), vec![]);
}

#[test]
fn two_mice_that_hold_the_same_button_each_let_go_of_their_own() {
    let mut h = host(Fake::default(), Script::default());
    for (dev, value) in [(MOUSE, 1), (SWITCH, 1), (SWITCH, 0)] {
        h.frame(dev, &[raw(KEY, BTN_RIGHT, value)]);
    }
    assert_eq!(left_down(&all(&mut h)), vec![(MOUSE.id, BTN_RIGHT)]);
    h.frame(MOUSE, &[raw(KEY, BTN_RIGHT, 0)]);
    assert_eq!(left_down(&all(&mut h)), vec![]);
}

#[test]
fn a_release_meant_for_another_copy_leaves_the_rest_of_its_frame_where_it_came_from() {
    let down = PointerAct::Down(Button::Left, p(100, 100));
    let mut h = host(Fake::default(), at_move(&[down]));
    h.frame(MOUSE, &[raw(REL, 0, 9)]);
    let _ = all(&mut h);
    h.desk.sent.lock().unwrap().clear();
    let (step, lift, wheel) = (raw(REL, 0, 2), raw(KEY, BTN_LEFT, 0), raw(REL, WHEEL, 1));
    h.frame(SWITCH, &[step, lift, wheel]);
    let end = raw(SYN, 0, 0);
    let want = vec![
        (SWITCH.id, vec![step, end]),
        (MOUSE.id, vec![lift, end]),
        (SWITCH.id, vec![wheel, end]),
    ];
    assert_eq!(all(&mut h), want);
}

#[test]
fn a_device_pulled_out_is_no_longer_where_a_release_goes() {
    let down = PointerAct::Down(Button::Left, p(100, 100));
    let mut h = host(Fake::default(), at_move(&[down]));
    h.frame(MOUSE, &[raw(REL, 0, 9)]);
    let _ = all(&mut h);
    h.gone(MOUSE.id);
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 0)]);
    let last = all(&mut h).last().map(|(dev, _)| *dev);
    assert_eq!(last, Some(SWITCH.id));
}

#[test]
fn a_press_let_go_twice_comes_up_once_and_holds_nothing() {
    let mut h = host(Fake::default(), Script::default());
    for value in [1, 1, 0, 0] {
        h.frame(SWITCH, &[raw(KEY, BTN_RIGHT, value)]);
    }
    let writes = all(&mut h);
    assert_eq!(left_down(&writes), vec![]);
    assert!(writes.iter().all(|(dev, _)| *dev == SWITCH.id));
}

#[test]
fn what_waits_for_another_copy_still_waits_the_gap_after_the_press() {
    let down = PointerAct::Down(Button::Left, p(100, 100));
    let mut h = host(Fake::default(), at_move(&[down]));
    h.frame(MOUSE, &[raw(REL, 0, 9)]);
    h.frame(SWITCH, &[raw(KEY, BTN_LEFT, 0)]);
    assert_eq!(h.desk.sent.lock().unwrap().len(), 1, "only the press went");
    let gap = table().hook.press_gap_ms * 1_000;
    assert_eq!(h.deadline(), Some(Mono::from_us(gap)));
}
