//! The set-up kept with its connection: once per connection, and again on a new one or after a no.

use super::super::ready::Ready;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A connection, and how often it was set up.
#[derive(Default)]
struct Conn(AtomicUsize);

impl Conn {
    fn setups(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// Sets `c` up; the answer is `yes`.
fn setup(c: &Conn, yes: bool) -> bool {
    c.0.fetch_add(1, Ordering::SeqCst);
    yes
}

const NO: &str = "no";

#[test]
fn a_connection_is_set_up_once_and_a_new_one_again() {
    let ready = Ready::default();
    let first = Arc::new(Conn::default());
    for _ in 0..3 {
        let got = ready.on(Arc::clone(&first), |c| Ok(setup(c, true)), || NO);
        assert!(got.is_ok());
    }
    assert_eq!(first.setups(), 1);
    let second = Arc::new(Conn::default());
    let got = ready.on(Arc::clone(&second), |c| Ok(setup(c, true)), || NO);
    assert!(got.is_ok());
    assert_eq!(second.setups(), 1, "the new connection was set up");
}

#[test]
fn a_no_or_an_error_is_tried_again_at_the_next_use() {
    let ready = Ready::default();
    let conn = Arc::new(Conn::default());
    let refused = ready.on(Arc::clone(&conn), |c| Ok(setup(c, false)), || NO);
    assert_eq!(refused.err(), Some(NO));
    let failed = ready.on(Arc::clone(&conn), |_| Err("lost"), || NO);
    assert_eq!(failed.err(), Some("lost"));
    let got = ready.on(Arc::clone(&conn), |c| Ok(setup(c, true)), || NO);
    assert!(got.is_ok());
    assert_eq!(conn.setups(), 2);
}
