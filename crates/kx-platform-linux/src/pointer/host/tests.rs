//! The host over a fake system and a scripted engine: what passes, what the engine sends, in what order, and a panic.

use super::{Desk, Dev, Host, Look, refusal, stale, stalled};
use crate::pointer::frame::Raw;
use crate::pointer::stats::Stats;
use crate::pointer::{TABLE, Table};
use kx_module_api::Mono;
use kx_module_api::ports::{
    Button, HookError, Point, PointerAct, PointerEngine, PointerEvent, Scan,
};
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

const SYN: u16 = 0;
const KEY: u16 = 1;
const REL: u16 = 2;
const BTN_LEFT: u16 = 0x110;
const BTN_RIGHT: u16 = 0x111;
const MOUSE: Dev = Dev { id: 7, scale: None };

const fn raw(kind: u16, code: u16, value: i32) -> Raw {
    Raw { kind, code, value }
}

const fn p(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped pointer table reads")
}

/// Every write, by device.
type Writes = Arc<Mutex<Vec<(u64, Vec<Raw>)>>>;

/// The system: what the X server says, and every write by device.
#[derive(Default)]
struct Fake {
    look: Look,
    sent: Writes,
    refuse: bool,
    /// The clock, in µs.
    at: Cell<u64>,
}

impl Desk for Fake {
    fn now(&self) -> Mono {
        Mono::from_us(self.at.get())
    }

    fn look(&self) -> Look {
        self.look
    }

    fn send(&mut self, dev: u64, raws: &[Raw]) -> bool {
        self.sent.lock().unwrap().push((dev, raws.to_vec()));
        !self.refuse
    }
}

/// An engine that drops left presses, pushes `acts` on each one, `moving` at the first move and `lifts` at the first
/// left release, which it drops when it pushed, and panics on a right press when told.
#[derive(Default)]
struct Script {
    acts: Vec<PointerAct>,
    moving: Vec<PointerAct>,
    lifts: Vec<PointerAct>,
    panics: bool,
    heard: Arc<Mutex<Vec<PointerEvent>>>,
    released: Arc<AtomicU32>,
    dropped: Arc<AtomicU32>,
    settled: Arc<AtomicU32>,
}

impl PointerEngine for Script {
    fn on(&mut self, event: PointerEvent, _: Mono, acts: &mut Vec<PointerAct>) -> bool {
        self.heard.lock().unwrap().push(event);
        let button = match event {
            PointerEvent::Down { button, .. } => button,
            PointerEvent::Move { .. } => {
                acts.append(&mut self.moving);
                return false;
            }
            PointerEvent::Up { .. } => {
                acts.append(&mut self.lifts);
                return !acts.is_empty();
            }
            PointerEvent::Esc => return false,
        };
        assert!(
            !(self.panics && button == Button::Right),
            "a scripted panic"
        );
        acts.extend(self.acts.iter().copied());
        button == Button::Left
    }

    fn settle(&mut self, _: Mono, _: &mut Vec<PointerAct>) {
        self.settled.fetch_add(1, Ordering::Relaxed);
    }

    fn deadline(&self) -> Option<Mono> {
        None
    }

    fn has_notes(&self) -> bool {
        false
    }

    fn release(&mut self, acts: &mut Vec<PointerAct>) {
        self.released.fetch_add(1, Ordering::Relaxed);
        acts.push(PointerAct::KeyUp(Scan::new(1)));
    }

    fn max_acts(&self) -> usize {
        8
    }
}

impl Drop for Script {
    fn drop(&mut self) {
        self.dropped.fetch_add(1, Ordering::Relaxed);
    }
}

fn keys(scan: Scan) -> Option<u16> {
    crate::keycodes::KEYCODES.as_ref()?.evdev(scan)
}

fn host(fake: Fake, script: Script) -> Host<Fake> {
    let stats = Arc::new(Stats::default());
    Host::new(fake, table(), keys, Box::new(script), p(100, 100), stats)
}

fn sent(h: &Host<Fake>) -> Vec<Vec<Raw>> {
    h.desk
        .sent
        .lock()
        .unwrap()
        .iter()
        .map(|(_, r)| r.clone())
        .collect()
}

#[test]
fn a_move_the_engine_lets_pass_goes_on_as_it_came() {
    let script = Script::default();
    let heard = Arc::clone(&script.heard);
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(REL, 0, 3), raw(REL, 1, -2)]);
    assert_eq!(
        sent(&h),
        vec![vec![raw(REL, 0, 3), raw(REL, 1, -2), raw(SYN, 0, 0)]]
    );
    assert_eq!(
        *heard.lock().unwrap(),
        vec![PointerEvent::Move { at: p(103, 98) }]
    );
}

#[test]
fn a_press_takes_the_x_servers_place_unless_its_frame_moved_first() {
    let fake = Fake {
        look: Look {
            ours: true,
            dpi: 120,
            at: Some(p(5, 6)),
        },
        ..Fake::default()
    };
    let script = Script::default();
    let heard = Arc::clone(&script.heard);
    let mut h = host(fake, script);
    h.frame(MOUSE, &[raw(KEY, BTN_RIGHT, 1)]);
    h.frame(MOUSE, &[raw(REL, 0, 2), raw(KEY, BTN_RIGHT, 0)]);
    let down = PointerEvent::Down {
        button: Button::Right,
        at: p(5, 6),
        ours: true,
        dpi: 120,
    };
    let moved = PointerEvent::Move { at: p(7, 6) };
    let up = PointerEvent::Up {
        button: Button::Right,
        at: p(7, 6),
        ours: true,
    };
    assert_eq!(*heard.lock().unwrap(), vec![down, moved, up]);
}

#[test]
fn an_engine_that_panics_lets_go_once_then_everything_passes() {
    let mut script = Script::default();
    script.panics = true;
    let (released, dropped) = (Arc::clone(&script.released), Arc::clone(&script.dropped));
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(KEY, BTN_RIGHT, 1)]);
    h.frame(MOUSE, &[raw(KEY, BTN_LEFT, 1)]);
    h.stop();
    assert_eq!(
        (
            released.load(Ordering::Relaxed),
            dropped.load(Ordering::Relaxed)
        ),
        (1, 1)
    );
    let want = vec![
        vec![raw(KEY, 1, 0), raw(SYN, 0, 0)],
        vec![raw(KEY, BTN_RIGHT, 1), raw(SYN, 0, 0)],
        vec![raw(KEY, BTN_LEFT, 1), raw(SYN, 0, 0)],
    ];
    assert_eq!(sent(&h), want, "the let-go, then both presses as they came");
}

#[test]
fn the_stop_lets_go_and_a_refused_write_is_counted() {
    let script = Script::default();
    let released = Arc::clone(&script.released);
    let fake = Fake {
        refuse: true,
        ..Fake::default()
    };
    let stats = Arc::new(Stats::default());
    let mut h = Host::new(
        fake,
        table(),
        keys,
        Box::new(script),
        p(0, 0),
        Arc::clone(&stats),
    );
    h.frame(MOUSE, &[raw(REL, 0, 1)]);
    h.stop();
    assert_eq!(released.load(Ordering::Relaxed), 1);
    assert_eq!((stats.now().events, stats.now().send_errors), (1, 2));
}

#[test]
fn a_start_with_no_mouse_asks_for_the_setup_only_while_its_rule_is_missing() {
    let t = table();
    assert_eq!(refusal(t, true, true), HookError::Setup);
    assert_eq!(
        refusal(t, true, false),
        HookError::Refused(t.refused.denied)
    );
    assert_eq!(
        refusal(t, false, true),
        HookError::Refused(t.refused.none),
        "no mouse at all"
    );
}

#[test]
fn a_batch_counts_as_stalled_only_past_the_limit_and_never_while_waiting() {
    assert!(!stalled(0, 9_000_000, 2_000_000), "the thread waits");
    assert!(
        !stalled(1_001, 2_001_000, 2_000_000),
        "begun at 1 ms, 2 s ago"
    );
    assert!(stalled(1_001, 2_001_001, 2_000_000));
}

#[test]
fn the_engine_settles_only_when_woken_due_or_holding_notes() {
    let script = Script::default();
    let settled = Arc::clone(&script.settled);
    let mut h = host(Fake::default(), script);
    h.frame(MOUSE, &[raw(REL, 0, 1)]);
    h.turn(false);
    assert_eq!(settled.load(Ordering::Relaxed), 0, "a frame alone");
    h.turn(true);
    assert_eq!(settled.load(Ordering::Relaxed), 1);
}

#[test]
fn the_screens_are_read_again_only_once_they_are_as_old_as_the_table_says() {
    let (read, every) = (Some(Mono::from_us(1_000)), 2_000);
    assert!(stale(None, Mono::from_us(0), every), "never read");
    assert!(!stale(read, Mono::from_us(2_999), every));
    assert!(stale(read, Mono::from_us(3_000), every));
    assert!(
        !stale(read, Mono::from_us(0), every),
        "a clock that went back"
    );
}

mod gap;
mod two;
