//! A connection's line: its deadline, one wait for a peer gone quiet, and an answer read after a write that broke.

use super::{Script, get, script, target};
use crate::wire::{Line, exchange};
use std::io::{self, ErrorKind, Read, Write};
use std::time::{Duration, Instant};

/// Longer than any test takes.
const LATER: Duration = Duration::from_secs(60);

/// A stream whose every write fails as `kind`, and whose reads are `reads`.
struct Broken {
    kind: ErrorKind,
    reads: Script,
}

impl Read for Broken {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads.read(buf)
    }
}

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(self.kind.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What `work` gave, or the kind of its fault.
fn kind<T>(work: io::Result<T>) -> Result<T, ErrorKind> {
    work.map_err(|e| e.kind())
}

#[test]
fn past_its_deadline_a_line_gives_nothing_more_until_it_is_lifted() {
    let mut line = Line::new(script(b"abc", 1), Instant::now());
    let mut buf = [0u8; 4];
    assert_eq!(kind(line.read(&mut buf)), Err(ErrorKind::TimedOut));
    assert_eq!(kind(line.write(b"x")), Err(ErrorKind::TimedOut));
    line.lift();
    assert_eq!(kind(line.read(&mut buf)), Ok(1));
    assert_eq!(kind(line.write(b"x")), Ok(1));
}

#[test]
fn a_wait_that_ran_out_is_one_stall_and_no_second_wait() {
    let reads = [Err(ErrorKind::WouldBlock), Ok(b"late".to_vec())].into();
    let quiet = Script {
        reads,
        ..Script::default()
    };
    let mut line = Line::new(quiet, Instant::now() + LATER);
    let mut buf = [0u8; 4];
    for _ in 0..2 {
        assert_eq!(kind(line.read(&mut buf)), Err(ErrorKind::TimedOut));
    }
    let full = Broken {
        kind: ErrorKind::WouldBlock,
        reads: script(b"", 1),
    };
    let mut line = Line::new(full, Instant::now() + LATER);
    assert_eq!(kind(line.write(b"x")), Err(ErrorKind::TimedOut));
    assert_eq!(kind(line.read(&mut buf)), Err(ErrorKind::TimedOut));
}

#[test]
fn an_answer_sent_before_the_whole_request_is_still_read() {
    for kind in [ErrorKind::BrokenPipe, ErrorKind::ConnectionReset] {
        let reads = script(b"HTTP/1.1 401 No\r\nContent-Length: 0\r\n\r\n", 9);
        let line = Line::new(Broken { kind, reads }, Instant::now() + LATER);
        let got = exchange(line, &get(&target(), &[]));
        assert_eq!(got.map(|r| r.head.status), Ok(401));
    }
}

#[test]
fn a_write_that_broke_with_no_answer_is_the_connection() {
    let line = Broken {
        kind: ErrorKind::BrokenPipe,
        reads: script(b"", 1),
    };
    let line = Line::new(line, Instant::now() + LATER);
    let got = exchange(line, &get(&target(), &[]));
    assert_eq!(got.err(), Some(crate::NetError::Net));
}
