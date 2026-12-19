//! The writes owed: their order, the gap after each press the hook makes, and the stop that sends them all.

use super::super::later::{Later, Out};
use super::{KEY, REL, raw};
use kx_module_api::Mono;
use std::time::Duration;

const GAP_MS: u64 = 80;

fn later() -> Later {
    Later::new(Duration::from_millis(GAP_MS))
}

fn out(dev: u64, value: i32, press: bool) -> Out {
    let kind = if press { KEY } else { REL };
    Out {
        dev,
        raws: vec![raw(kind, 0, value)],
        press,
    }
}

const fn ms(n: u64) -> Mono {
    Mono::from_us(n * 1_000)
}

#[test]
fn writes_go_at_once_in_order_while_no_press_was_made() {
    let mut l = later();
    l.put(out(1, 1, false));
    l.put(out(2, 2, false));
    assert_eq!(l.take(ms(0)), vec![out(1, 1, false), out(2, 2, false)]);
    assert_eq!(l.due(), None);
}

#[test]
fn what_follows_a_press_waits_the_gap_then_goes_in_order() {
    let mut l = later();
    l.put(out(1, 1, true));
    l.put(out(1, 2, false));
    assert_eq!(l.take(ms(5)), vec![out(1, 1, true)]);
    l.put(out(1, 3, false));
    assert_eq!(l.take(ms(5 + GAP_MS - 1)), vec![]);
    assert_eq!(l.due(), Some(ms(5 + GAP_MS)));
    let both = vec![out(1, 2, false), out(1, 3, false)];
    assert_eq!(l.take(ms(5 + GAP_MS)), both);
    assert_eq!(l.due(), None);
}

#[test]
fn a_press_owed_inside_a_gap_starts_its_own_gap_when_it_goes() {
    let mut l = later();
    l.put(out(1, 1, true));
    assert_eq!(l.take(ms(0)), vec![out(1, 1, true)]);
    l.put(out(1, 2, true));
    l.put(out(1, 3, false));
    assert_eq!(l.take(ms(GAP_MS)), vec![out(1, 2, true)]);
    assert_eq!(l.due(), Some(ms(GAP_MS * 2)));
    assert_eq!(l.take(ms(GAP_MS * 2)), vec![out(1, 3, false)]);
}

#[test]
fn the_stop_takes_every_write_owed_at_once_and_an_empty_one_is_never_owed() {
    let mut l = later();
    l.put(Out {
        dev: 1,
        raws: Vec::new(),
        press: true,
    });
    assert_eq!(l.take(ms(0)), vec![], "an empty write starts no gap");
    l.put(out(1, 1, true));
    l.put(out(1, 2, false));
    assert_eq!(l.take(ms(0)), vec![out(1, 1, true)]);
    l.put(out(2, 3, false));
    assert_eq!(l.all(), vec![out(1, 2, false), out(2, 3, false)]);
    assert_eq!(l.due(), None);
    l.put(out(1, 4, false));
    assert_eq!(l.take(ms(1)), vec![out(1, 4, false)], "the gap ended");
}
