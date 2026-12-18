//! One HTTP/1.1 request over a scripted stream or a local server on the loopback: the head it sends, the answers it
//! reads and refuses, each way a body ends, and the waits. None reaches the network.

mod ask;
mod body;
mod dial;
mod head;
mod line;

use crate::wire::exchange;
use crate::{Call, NetError, Reply, Target, Verb};
use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read, Write};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// A stop flag no test sets.
static NEVER: AtomicBool = AtomicBool::new(false);

/// A stream whose reads give the scripted pieces in order, then end, and whose writes are kept.
#[derive(Default)]
struct Script {
    /// What each read gives: bytes, or a fault.
    reads: VecDeque<Result<Vec<u8>, ErrorKind>>,
    /// Every byte written so far.
    sent: Arc<Mutex<Vec<u8>>>,
}

impl Read for Script {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut piece = match self.reads.pop_front() {
            None => return Ok(0),
            Some(Err(kind)) => return Err(kind.into()),
            Some(Ok(piece)) => piece,
        };
        let n = piece.len().min(buf.len());
        buf[..n].copy_from_slice(&piece[..n]);
        let rest = piece.split_off(n);
        if !rest.is_empty() {
            self.reads.push_front(Ok(rest));
        }
        Ok(n)
    }
}

impl Write for Script {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.sent.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The scripted stream that gives `text` in pieces of `step` bytes.
fn script(text: &[u8], step: usize) -> Script {
    let reads = text.chunks(step).map(|c| Ok(c.to_vec())).collect();
    Script {
        reads,
        ..Script::default()
    }
}

/// A GET of a fixed address that keeps the answer's headers `keep`.
fn get<'a>(target: &'a Target, keep: &'a [&'a str]) -> Call<'a> {
    Call {
        target,
        verb: Verb::Get,
        fields: &[],
        body: &[],
        keep,
        stall_s: 30,
        stop: &NEVER,
    }
}

/// The address the tests ask.
fn target() -> Target {
    Target::parse("https://models.example/m.bin").unwrap()
}

/// The answer `text` gives a GET, read `step` bytes at a time.
fn answer(text: &[u8], step: usize, keep: &[&str]) -> Result<Reply, NetError> {
    exchange(script(text, step), &get(&target(), keep))
}

/// Every byte of `reply`'s body, or the fault that ended it.
fn drain(reply: &mut Reply) -> Result<Vec<u8>, NetError> {
    let (mut out, mut buf) = (Vec::new(), [0u8; 4]);
    loop {
        match reply.body.read(&mut buf)? {
            0 => return Ok(out),
            n => out.extend_from_slice(&buf[..n]),
        }
    }
}
