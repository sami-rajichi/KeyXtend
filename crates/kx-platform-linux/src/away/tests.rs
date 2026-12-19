//! The away table reads, and each lock flag and sleep signal gives its note; the live watch against a stand-in logind
//! on the test's own bus is `live`, run as `testbus` says.

use super::*;

#[cfg(target_os = "linux")]
mod live;

#[test]
fn the_shipped_table_reads_with_a_wait() {
    let t = TABLE.as_ref().expect("away.toml reads");
    assert!(t.wait() > Duration::ZERO);
    assert!(
        t.logind.own.starts_with(&t.logind.manager),
        "the alias is logind's"
    );
}

#[test]
fn the_lock_flag_tells_locked_and_unlocked() {
    assert_eq!(lock_note(true), SessionNote::Locked);
    assert_eq!(lock_note(false), SessionNote::Unlocked);
    assert!(lock_note(true).away() && !lock_note(false).away());
}

#[test]
fn the_sleep_signal_tells_sleeping_before_and_woke_after() {
    assert_eq!(sleep_note(true), SessionNote::Sleeping);
    assert_eq!(sleep_note(false), SessionNote::Woke);
    assert!(sleep_note(true).away() && !sleep_note(false).away());
}
