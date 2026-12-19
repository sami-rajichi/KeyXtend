use super::*;
use std::fs::File;
use std::io::{Read, Write};

/// A wait no healthy pipe needs.
const WAIT: Duration = Duration::from_secs(10);
/// A wait a silent end lets run out.
const SHORT: Duration = Duration::from_millis(50);
/// A size past any pipe's room.
const BIG: usize = 1 << 20;

/// A pipe whose far end is sent `bytes`, then closed.
fn sent(bytes: &[u8]) -> OwnedFd {
    let (ours, theirs) = pipe().unwrap();
    File::from(theirs).write_all(bytes).unwrap();
    ours
}

#[test]
fn a_whole_transfer_reads_to_the_senders_end() {
    assert_eq!(
        drain(&sent(b"hello"), 100, 2, WAIT),
        Drained::Whole(b"hello".to_vec())
    );
    assert_eq!(drain(&sent(b""), 100, 2, WAIT), Drained::Whole(Vec::new()));
}

#[test]
fn a_transfer_past_the_cap_stops_and_counts_what_came() {
    assert_eq!(drain(&sent(&[7; 10]), 5, 4, WAIT), Drained::Over(8));
    assert_eq!(
        drain(&sent(&[7; 5]), 5, 4, WAIT),
        Drained::Whole(vec![7; 5]),
        "the cap itself fits"
    );
}

#[test]
fn a_silent_sender_is_lost_once_its_wait_runs_out() {
    let (ours, _theirs) = pipe().unwrap();
    assert_eq!(drain(&ours, 100, 4, SHORT), Drained::Lost);
}

#[test]
fn a_fill_reaches_a_reader_whole() {
    let (theirs, ours) = rustix::pipe::pipe().unwrap();
    assert!(fill(&ours, b"copy", WAIT));
    drop(ours);
    let mut got = Vec::new();
    File::from(theirs).read_to_end(&mut got).unwrap();
    assert_eq!(got, b"copy");
}

#[test]
fn a_fill_gives_up_on_a_reader_that_went_or_stalls() {
    let (theirs, ours) = rustix::pipe::pipe().unwrap();
    drop(theirs);
    assert!(!fill(&ours, b"copy", WAIT), "the reader went");
    let (_stalled, ours) = rustix::pipe::pipe().unwrap();
    assert!(!fill(&ours, &vec![1; BIG], SHORT), "the reader never reads");
}
