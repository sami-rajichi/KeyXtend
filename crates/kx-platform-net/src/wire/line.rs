//! A connection's line under TLS: a deadline over the whole handshake, a wait that ran out told as one stall, and a
//! write that broke left to the read behind it, as a server may answer and close before it has the whole request.

use super::fault;
use crate::NetError;
use std::io::{self, ErrorKind, IoSlice, Read, Write};
use std::time::Instant;

/// A stream whose own waits bound each read and write, and whose deadline bounds them all until it is lifted.
pub(crate) struct Line<S> {
    stream: S,
    /// When the line gives nothing more; a wait that ran out sets it, so no later one is waited for.
    until: Option<Instant>,
    /// A write broke: later ones are dropped, and the reads tell an answer or the fault.
    broken: bool,
}

impl<S> Line<S> {
    /// `stream`, with nothing read or written from `until` on.
    pub(crate) fn new(stream: S, until: Instant) -> Self {
        Self {
            stream,
            until: Some(until),
            broken: false,
        }
    }

    /// Lifts the deadline: each wait alone counts from here.
    pub(crate) fn lift(&mut self) {
        self.until = None;
    }

    /// Does `work` before the deadline. A wait that ran out is always `TimedOut`, as TLS takes `WouldBlock` for a
    /// step done once any byte came.
    fn timed<T>(&mut self, work: impl FnOnce(&mut S) -> io::Result<T>) -> io::Result<T> {
        if self.until.is_some_and(|until| Instant::now() >= until) {
            return Err(ErrorKind::TimedOut.into());
        }
        let done = work(&mut self.stream);
        if done.as_ref().is_err_and(|e| fault(e) == NetError::Stall) {
            self.until = Some(Instant::now());
            return Err(ErrorKind::TimedOut.into());
        }
        done
    }

    /// Writes `len` bytes by `work`, or drops them once a write broke.
    fn put(
        &mut self,
        len: usize,
        work: impl FnOnce(&mut S) -> io::Result<usize>,
    ) -> io::Result<usize> {
        if self.broken {
            return Ok(len);
        }
        match self.timed(work) {
            Err(e) if !matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted) => {
                self.broken = true;
                Ok(len)
            }
            put => put,
        }
    }
}

impl<S: Read> Read for Line<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.timed(|s| s.read(buf))
    }
}

impl<S: Write> Write for Line<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.put(buf.len(), |s| s.write(buf))
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        let len = bufs.iter().map(|b| b.len()).sum();
        self.put(len, |s| s.write_vectored(bufs))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.put(0, |s| s.flush().map(|()| 0)).map(drop)
    }
}
